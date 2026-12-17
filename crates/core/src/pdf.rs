//! HTML to PDF through a headless Chromium-based browser, driven over the DevTools protocol.
//!
//! The HTML goes in and the PDF comes back over a local websocket, so the browser never reads
//! or writes our files. That keeps sandboxed browsers (e.g. Flatpak Chrome) working.

pub(crate) mod reading_order;

use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use serde_json::{Value, json};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::{Error, Result};

/// Set to a browser executable to use it instead of searching PATH.
pub const BROWSER_ENV: &str = "DEJAPPLY_BROWSER";

const CANDIDATES: &[&str] = &[
    "chromium",
    "chromium-browser",
    "google-chrome-stable",
    "google-chrome",
    "brave-browser",
    "microsoft-edge-stable",
    "microsoft-edge",
];

const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Renders `html` to PDF bytes with the first browser that works.
pub(crate) fn html_to_pdf(html: &str) -> Result<Vec<u8>> {
    let browsers = browsers();
    if browsers.is_empty() {
        return Err(Error::Pdf(format!(
            "no Chromium-based browser found (tried {}); install Chromium or Chrome, or set {BROWSER_ENV}",
            CANDIDATES.join(", ")
        )));
    }
    let mut failures = Vec::new();
    for browser in &browsers {
        match print(browser, html) {
            Ok(pdf) => return Ok(pdf),
            Err(err) => failures.push(format!("{}: {err}", browser.display())),
        }
    }
    Err(Error::Pdf(failures.join("; ")))
}

/// Extracts text in PDF content order. Chrome uses ActualText for alternate font glyphs
/// (including the plus sign in some fonts), which must override their glyph codes.
pub(crate) fn extract_text(path: &Path) -> Result<String> {
    extract_document_text(path)
        .map_err(|err| Error::Pdf(format!("could not extract PDF text: {err}")))
}

fn extract_document_text(path: &Path) -> lopdf::Result<String> {
    let document = lopdf::Document::load(path)?;
    let mut text = String::new();
    for page in document.get_pages().into_values() {
        let fonts = document.get_page_fonts(page)?;
        let encodings = fonts
            .iter()
            .map(|(name, font)| Ok((name.clone(), font.get_font_encoding(&document)?)))
            .collect::<lopdf::Result<std::collections::BTreeMap<_, _>>>()?;
        let content = document.get_and_decode_page_content(page)?;
        let mut encoding = None;
        let mut marked = Vec::new();
        for operation in content.operations {
            let suppressed = marked.iter().any(|actual| *actual);
            match operation.operator.as_str() {
                "BDC" => {
                    let actual = operation
                        .operands
                        .get(1)
                        .and_then(|value| value.as_dict().ok())
                        .and_then(|properties| properties.get(b"ActualText").ok());
                    if let Some(actual) = actual.filter(|_| !suppressed) {
                        text.push_str(&lopdf::decode_text_string(actual)?);
                    }
                    marked.push(actual.is_some());
                }
                "BMC" => marked.push(false),
                "EMC" => {
                    marked.pop();
                }
                "Tf" => {
                    encoding = operation
                        .operands
                        .first()
                        .and_then(|value| value.as_name().ok())
                        .and_then(|name| encodings.get(name));
                }
                "Tj" | "TJ" | "'" | "\"" if !suppressed => {
                    if matches!(operation.operator.as_str(), "'" | "\"") && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    if let Some(encoding) = encoding {
                        // The quote operators' leading operands are word/character spacing.
                        let operands = if operation.operator == "\"" {
                            operation.operands.get(2..).unwrap_or_default()
                        } else {
                            &operation.operands
                        };
                        append_pdf_text(&mut text, encoding, operands)?;
                    }
                }
                "ET" | "T*" if !suppressed && !text.ends_with('\n') => text.push('\n'),
                _ => {}
            }
        }
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    Ok(text)
}

fn append_pdf_text(
    text: &mut String,
    encoding: &lopdf::Encoding<'_>,
    operands: &[lopdf::Object],
) -> lopdf::Result<()> {
    for operand in operands {
        match operand {
            lopdf::Object::String(bytes, _) => {
                text.push_str(&lopdf::Document::decode_text(encoding, bytes)?)
            }
            lopdf::Object::Array(values) => append_pdf_text(text, encoding, values)?,
            lopdf::Object::Integer(offset) if *offset < -100 => text.push(' '),
            lopdf::Object::Real(offset) if *offset < -100.0 => text.push(' '),
            _ => {}
        }
    }
    Ok(())
}

fn browsers() -> Vec<PathBuf> {
    if let Some(browser) = std::env::var_os(BROWSER_ENV).filter(|b| !b.is_empty()) {
        return vec![browser.into()];
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut found: Vec<PathBuf> = Vec::new();
    for name in CANDIDATES {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                let canonical = candidate
                    .canonicalize()
                    .unwrap_or_else(|_| candidate.clone());
                if !found
                    .iter()
                    .any(|f| f.canonicalize().ok().as_ref() == Some(&canonical))
                {
                    found.push(candidate);
                }
                break;
            }
        }
    }
    found
}

/// Kills the browser and removes its throwaway profile when printing ends, however it ends.
struct Browser {
    child: Child,
    profile: PathBuf,
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

fn print(executable: &Path, html: &str) -> Result<Vec<u8>, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let profile = std::env::temp_dir().join(format!("dejapply-pdf-{}-{nanos}", std::process::id()));
    let mut child = Command::new(executable)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-extensions",
            "--disable-component-update",
            "--remote-debugging-port=0",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("could not start: {err}"))?;
    let stderr = child.stderr.take().ok_or("no stderr")?;
    let _browser = Browser { child, profile };

    let (sender, receiver) = mpsc::channel();
    // Keep reading stderr after the URL shows up, so the browser never blocks on a full pipe.
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some((_, url)) = line.split_once("DevTools listening on ") {
                let _ = sender.send(url.trim().to_owned());
            }
        }
    });
    let url = receiver
        .recv_timeout(STARTUP_TIMEOUT)
        .map_err(|_| "browser did not start its DevTools endpoint".to_owned())?;

    let mut cdp = Cdp::connect(&url)?;
    let target = cdp.call("Target.createTarget", json!({ "url": "about:blank" }), None)?;
    let target_id = target["targetId"].as_str().ok_or("no target id")?;
    let attached = cdp.call(
        "Target.attachToTarget",
        json!({ "targetId": target_id, "flatten": true }),
        None,
    )?;
    let session = attached["sessionId"]
        .as_str()
        .ok_or("no session id")?
        .to_owned();
    let session = Some(session.as_str());
    cdp.call("Page.enable", json!({}), session)?;
    let tree = cdp.call("Page.getFrameTree", json!({}), session)?;
    let frame_id = tree["frameTree"]["frame"]["id"]
        .as_str()
        .ok_or("no frame id")?
        .to_owned();
    cdp.call(
        "Page.setDocumentContent",
        json!({ "frameId": frame_id, "html": html }),
        session,
    )?;
    // Chromium prints CSS margin boxes before the page body in PDF stream order.
    // Its native print footer follows the body, so parsers see the name first.
    let ready = cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "document.fonts.ready.then(() => document.querySelector('template#pdf-footer')?.innerHTML)",
            "awaitPromise": true,
            "returnByValue": true
        }),
        session,
    )?;
    let mut options = json!({ "printBackground": true, "preferCSSPageSize": true });
    if let Some(footer) = ready["result"]["value"].as_str() {
        options["displayHeaderFooter"] = json!(true);
        options["headerTemplate"] = json!("<span></span>");
        options["footerTemplate"] = json!(footer);
    }
    let printed = cdp.call("Page.printToPDF", options, session)?;
    let data = printed["data"].as_str().ok_or("no PDF data")?;
    let _ = cdp.call("Browser.close", json!({}), None);
    base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|err| format!("invalid PDF data: {err}"))
}

struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
}

impl Cdp {
    fn connect(url: &str) -> Result<Self, String> {
        let (mut socket, _) = tungstenite::connect(url)
            .map_err(|err| format!("DevTools connection failed: {err}"))?;
        if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
            stream
                .set_read_timeout(Some(CALL_TIMEOUT))
                .map_err(|err| err.to_string())?;
        }
        Ok(Self { socket, next_id: 0 })
    }

    /// Sends a command and waits for its response, skipping events.
    fn call(
        &mut self,
        method: &str,
        params: Value,
        session: Option<&str>,
    ) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        self.socket
            .send(Message::text(message.to_string()))
            .map_err(|err| format!("{method}: {err}"))?;
        loop {
            let reply = self
                .socket
                .read()
                .map_err(|err| format!("{method}: {err}"))?;
            let Message::Text(text) = reply else { continue };
            let reply: Value =
                serde_json::from_str(text.as_str()).map_err(|err| err.to_string())?;
            if reply["id"].as_u64() != Some(id) {
                continue;
            }
            if let Some(error) = reply.get("error") {
                return Err(format!("{method}: {error}"));
            }
            return Ok(reply["result"].clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "starts a real browser"]
    fn timeline_repeats_footer_and_page_numbers() {
        let mut content = crate::templates::sample_content();
        content.basics.footer_note = "Consent granted".into();
        content.experience[0].bullets = (1..=90).map(|i| format!("Achievement {i}")).collect();
        let data = crate::DataDir::at("/nonexistent");
        let template = crate::templates::get(&data, "timeline").unwrap();
        let html = crate::templates::render(&template, &content).unwrap();
        let pdf = html_to_pdf(&html).unwrap();
        let document = lopdf::Document::load_mem(&pdf).unwrap();
        let pages = document.get_pages();
        assert!(pages.len() >= 2);
        for &page in pages.keys() {
            let text = document.extract_text(&[page]).unwrap();
            let compact = text.split_whitespace().collect::<String>();
            assert_eq!(compact.matches("Consentgranted").count(), 1, "page {page}");
            assert!(
                compact.contains(&format!("{page}of{}", pages.len())),
                "page {page}"
            );
            assert!(compact.find("Achievement").unwrap() < compact.find("Consentgranted").unwrap());
        }
    }

    /// Needs a Chromium-based browser: `cargo test -p dejapply-core -- --ignored pdf`.
    /// Set DEJAPPLY_PDF_OUT to a folder to keep the PDFs for a look.
    #[test]
    #[ignore = "starts a real browser"]
    fn prints_built_in_templates() {
        let mut content = crate::templates::sample_content();
        content.basics.summary = "I’ve built reliable systems.".into();
        content.experience[0]
            .bullets
            .push("Led the Łódź team.".into());
        let data = crate::DataDir::at("/nonexistent");
        for info in crate::templates::list(&data).expect("templates") {
            let name = info.name;
            let template = crate::templates::get(&data, &name).expect("template");
            let html = crate::templates::render(&template, &content).expect("render");
            let pdf = html_to_pdf(&html).expect("pdf");
            assert!(pdf.starts_with(b"%PDF-"), "{name} is a PDF");
            if let Some(dir) = std::env::var_os("DEJAPPLY_PDF_OUT") {
                std::fs::write(Path::new(&dir).join(format!("{name}.pdf")), &pdf).expect("write");
            }
            let file = tempfile::NamedTempFile::new().expect("temporary PDF");
            std::fs::write(file.path(), &pdf).expect("write PDF");
            let text = extract_text(file.path()).expect("extract PDF text");
            if let Some(dir) = std::env::var_os("DEJAPPLY_PDF_OUT") {
                std::fs::write(Path::new(&dir).join(format!("{name}.txt")), &text)
                    .expect("write text");
            }
            let job = &content.experience[0];
            assert!(
                text.trim_start().to_lowercase().starts_with("alex example"),
                "{name}: {text}"
            );
            assert!(
                text.contains("I’ve") && text.contains("Łódź"),
                "{name}: {text}"
            );
            assert!(
                text.find(&job.company).expect("company")
                    < text.find(&job.bullets[0]).expect("bullet"),
                "{name}: company must precede its bullets"
            );
            if name == "timeline" {
                let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    words.contains("English C1"),
                    "{name} reads language and level together"
                );
            }
            let headings = if name == "classic" {
                ["Summary", "Experience"]
            } else {
                ["About me", "Work experience"]
            };
            for heading in headings {
                assert!(
                    text.to_lowercase().contains(&heading.to_lowercase()),
                    "{name}: {heading} missing in {text}"
                );
            }
            assert!(
                text.contains(&content.basics.email),
                "{name}: email missing"
            );
            assert!(
                text.contains(&content.basics.phone),
                "{name}: phone missing in {text:?}"
            );
        }
    }
}

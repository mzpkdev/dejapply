//! HTML to PDF through a headless Chromium-based browser, driven over the DevTools protocol.
//!
//! The HTML goes in and the PDF comes back over a local websocket, so the browser never reads
//! or writes our files. That keeps sandboxed browsers (e.g. Flatpak Chrome) working.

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
pub const BROWSER_ENV: &str = "HOPESNDREAMS_BROWSER";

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
    let profile =
        std::env::temp_dir().join(format!("hopesndreams-pdf-{}-{nanos}", std::process::id()));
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
    cdp.call(
        "Runtime.evaluate",
        json!({ "expression": "document.fonts.ready.then(() => true)", "awaitPromise": true }),
        session,
    )?;
    let printed = cdp.call(
        "Page.printToPDF",
        json!({ "printBackground": true, "preferCSSPageSize": true }),
        session,
    )?;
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

    /// Needs a Chromium-based browser: `cargo test -p hopesndreams-core -- --ignored pdf`.
    /// Set HOPESNDREAMS_PDF_OUT to a folder to keep the PDFs for a look.
    #[test]
    #[ignore = "starts a real browser"]
    fn prints_built_in_templates() {
        let content = crate::templates::sample_content();
        let data = crate::DataDir::at("/nonexistent");
        for info in crate::templates::list(&data).expect("templates") {
            let name = info.name;
            let template = crate::templates::get(&data, &name).expect("template");
            let html = crate::templates::render(&template, &content).expect("render");
            let pdf = html_to_pdf(&html).expect("pdf");
            assert!(pdf.starts_with(b"%PDF-"), "{name} is a PDF");
            if let Some(dir) = std::env::var_os("HOPESNDREAMS_PDF_OUT") {
                std::fs::write(Path::new(&dir).join(format!("{name}.pdf")), &pdf).expect("write");
            }
        }
    }
}

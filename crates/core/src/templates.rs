//! Resume templates: Jinja-style HTML plus a stylesheet. Built-in ones ship in the binary;
//! your own live in `<data dir>/templates/<name>/{template.html,style.css}`.

use base64::Engine as _;
use minijinja::value::Serde;
use minijinja::{Environment, Value, context};

use crate::{DataDir, Error, Result, ResumeContent, Template, TemplateInfo};

pub const DEFAULT_TEMPLATE: &str = "classic";

const BUILT_IN: &[(&str, &str, &str)] = &[
    (
        DEFAULT_TEMPLATE,
        include_str!("../templates/classic/template.html"),
        include_str!("../templates/classic/style.css"),
    ),
    (
        "timeline",
        include_str!("../templates/timeline/template.html"),
        include_str!("../templates/timeline/style.css"),
    ),
];

// Embed at render time so get_template stays small and editable, even over MCP.
fn quicksand() -> Value {
    let font = base64::engine::general_purpose::STANDARD
        .encode(include_bytes!("../templates/timeline/Quicksand.ttf"));
    let license = include_str!("../templates/timeline/OFL.txt");
    Value::from_safe_string(format!(
        "/* {license} */
        @font-face {{ font-family: Quicksand; font-weight: 300 700;
          src: url(data:font/ttf;base64,{font}) format('truetype'); }}"
    ))
}

fn tenali() -> Value {
    let font = base64::engine::general_purpose::STANDARD.encode(include_bytes!(
        "../templates/timeline/TenaliRamakrishna.woff2"
    ));
    let license = include_str!("../templates/timeline/Tenali-OFL.txt");
    Value::from_safe_string(format!(
        "/* {license} */
        @font-face {{ font-family: Tenali; src: url(data:font/woff2;base64,{font}) format('woff2'); }}"
    ))
}

fn built_in(name: &str) -> Option<Template> {
    BUILT_IN
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|(name, html, css)| Template {
            name: (*name).to_owned(),
            html: (*html).to_owned(),
            css: (*css).to_owned(),
            built_in: true,
        })
}

fn check_name(name: &str) -> Result<()> {
    let valid = !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-');
    if valid {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "template names use lowercase letters, digits and dashes, got {name:?}"
        )))
    }
}

pub(crate) fn list(data_dir: &DataDir) -> Result<Vec<TemplateInfo>> {
    let mut templates: Vec<TemplateInfo> = BUILT_IN
        .iter()
        .map(|(name, ..)| TemplateInfo {
            name: (*name).to_owned(),
            built_in: true,
        })
        .collect();
    let dir = data_dir.templates();
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(templates),
        Err(source) => return Err(Error::Io { path: dir, source }),
    };
    let mut own: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().join("template.html").is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| check_name(name).is_ok() && built_in(name).is_none())
        .collect();
    own.sort();
    templates.extend(own.into_iter().map(|name| TemplateInfo {
        name,
        built_in: false,
    }));
    Ok(templates)
}

pub(crate) fn get(data_dir: &DataDir, name: &str) -> Result<Template> {
    if let Some(template) = built_in(name) {
        return Ok(template);
    }
    check_name(name)?;
    let dir = data_dir.templates().join(name);
    let html_path = dir.join("template.html");
    if !html_path.is_file() {
        return Err(Error::invalid(format!("no template named {name:?}")));
    }
    let html = std::fs::read_to_string(&html_path).map_err(Error::io(&html_path))?;
    let css_path = dir.join("style.css");
    let css = match std::fs::read_to_string(&css_path) {
        Ok(css) => css,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(source) => {
            return Err(Error::Io {
                path: css_path,
                source,
            });
        }
    };
    Ok(Template {
        name: name.to_owned(),
        html,
        css,
        built_in: false,
    })
}

/// Saves one of your templates after checking that it renders.
pub(crate) fn save(data_dir: &DataDir, template: &Template) -> Result<()> {
    check_name(&template.name)?;
    if built_in(&template.name).is_some() {
        return Err(Error::invalid(format!(
            "{:?} is built in; save your version under another name",
            template.name
        )));
    }
    render(template, &sample_content())?;
    let dir = data_dir.templates().join(&template.name);
    std::fs::create_dir_all(&dir).map_err(Error::io(&dir))?;
    for (file, text) in [
        ("template.html", &template.html),
        ("style.css", &template.css),
    ] {
        let path = dir.join(file);
        std::fs::write(&path, text).map_err(Error::io(&path))?;
    }
    Ok(())
}

pub(crate) fn delete(data_dir: &DataDir, name: &str) -> Result<()> {
    check_name(name)?;
    if built_in(name).is_some() {
        return Err(Error::invalid(format!(
            "{name:?} is built in and can't be deleted"
        )));
    }
    let dir = data_dir.templates().join(name);
    std::fs::remove_dir_all(&dir).map_err(Error::io(&dir))
}

/// Renders resume content to a full HTML document.
pub(crate) fn render(template: &Template, content: &ResumeContent) -> Result<String> {
    let mut env = Environment::new();
    env.add_function("quicksand", quicksand);
    env.add_function("tenali", tenali);
    env.add_filter("month", month);
    env.add_filter("show_issuer", show_issuer);
    env.add_filter("page_note", page_note);
    env.add_filter("daterange", daterange);
    env.add_template_owned("resume.html", template.html.clone())
        .map_err(|err| Error::Template(format!("{err:#}")))?;
    env.get_template("resume.html")
        .and_then(|t| {
            t.render(context! {
                resume => Value::from(Serde(content)),
                css => Value::from_safe_string(template.css.clone()),
            })
        })
        .map_err(|err| Error::Template(format!("{err:#}")))
}

/// Omit only a complete issuer prefix. "Git" is distinct from "GitHub", and a
/// mention later in a title need not identify the issuing organization.
fn show_issuer(issuer: &str, name: &str) -> bool {
    let issuer = issuer.trim().to_lowercase();
    !issuer.is_empty()
        && !name
            .trim()
            .to_lowercase()
            .strip_prefix(&issuer)
            .is_some_and(|rest| {
                rest.is_empty()
                    || rest.starts_with(char::is_whitespace)
                    || rest.starts_with([':', '–', '—'])
            })
}

/// Fit a short note into the timeline's 16 mm page margin. Leave longer notes in
/// the document flow, where they can wrap freely. Hex escaping keeps user text
/// inside the CSS string even if it contains quotes, backslashes or </style>.
fn page_note(note: &str) -> Option<String> {
    use std::fmt::Write as _;

    // Allow roughly four lines at 6.8 pt, including explicit line breaks.
    let lines: usize = note
        .lines()
        .map(|line| line.chars().count().div_ceil(120).max(1))
        .sum();
    if lines > 4 || note.trim().is_empty() {
        return None;
    }
    let mut css = String::new();
    for ch in note.chars() {
        write!(css, "\\{:x} ", ch as u32).expect("writing to a string");
    }
    Some(css)
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `"2024-03" | month` → "Mar 2024"; a bare year passes through.
fn month(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.split_once('-') {
        Some((year, m)) => match m.parse::<usize>() {
            Ok(m @ 1..=12) => format!("{} {year}", MONTHS[m - 1]),
            _ => value,
        },
        None => value,
    }
}

/// `start | daterange(end)` → "Mar 2021 – Present", "2019 – 2021".
fn daterange(start: Option<String>, end: Option<String>) -> String {
    let start = month(start);
    let end = end
        .filter(|e| !e.is_empty())
        .map(Some)
        .map(month)
        .unwrap_or_else(|| "Present".into());
    if start.is_empty() {
        end
    } else {
        format!("{start} – {end}")
    }
}

/// Content that uses every field, to check a template renders before saving it.
pub(crate) fn sample_content() -> ResumeContent {
    use crate::{
        Link, ResumeBasics, ResumeCertification, ResumeEducation, ResumeExperience, ResumeLanguage,
        ResumeProject, SkillGroup,
    };
    ResumeContent {
        basics: ResumeBasics {
            name: "Alex Example".into(),
            headline: "Backend Engineer".into(),
            email: "alex@example.com".into(),
            phone: "+48 600 000 000".into(),
            location: "Kraków, Poland".into(),
            links: vec![Link {
                label: "GitHub".into(),
                url: "https://github.com/example".into(),
            }],
            summary: "Backend engineer focused on reliable systems.".into(),
            footer_note: "I consent to processing my data for this application.".into(),
        },
        custom_sections: vec![crate::ResumeCustomSection {
            title: "Speaking".into(),
            items: vec![crate::ResumeCustomSectionItem {
                title: "Scaling Rust".into(),
                subtitle: "Systems meetup".into(),
                date: Some("2024-06".into()),
                url: Some("https://example.com/talk".into()),
            }],
        }],
        experience: vec![ResumeExperience {
            company: "Acme".into(),
            title: "Senior Engineer".into(),
            location: "Remote".into(),
            start: "2021-03".into(),
            end: None,
            summary: "Payments platform.".into(),
            bullets: vec!["Cut p99 latency by 80%".into()],
            technologies: vec!["Rust".into(), "PostgreSQL".into()],
        }],
        skills: vec![SkillGroup {
            category: "Programming".into(),
            skills: vec!["Rust".into()],
        }],
        education: vec![ResumeEducation {
            institution: "AGH".into(),
            degree: "MSc".into(),
            field: "Computer Science".into(),
            start: Some("2014".into()),
            end: Some("2019".into()),
            details: String::new(),
        }],
        certifications: vec![ResumeCertification {
            name: "CKA".into(),
            issuer: "CNCF".into(),
            issued: Some("2023-05".into()),
            url: None,
        }],
        languages: vec![ResumeLanguage {
            language: "English".into(),
            level: "C1".into(),
        }],
        projects: vec![ResumeProject {
            name: "Déjà Apply".into(),
            role: "Author".into(),
            url: Some("https://example.com".into()),
            summary: "Job application tracker.".into(),
            bullets: vec!["MCP server in Rust".into()],
            technologies: vec!["Tauri".into()],
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_filters() {
        assert_eq!(month(Some("2024-03".into())), "Mar 2024");
        assert_eq!(month(Some("2024".into())), "2024");
        assert_eq!(
            daterange(Some("2021-03".into()), None),
            "Mar 2021 – Present"
        );
        assert_eq!(
            daterange(Some("2019".into()), Some("2021-12".into())),
            "2019 – Dec 2021"
        );
    }

    #[test]
    fn built_in_templates_render_and_escape() -> Result<()> {
        let mut content = sample_content();
        content.basics.name = "<script>x</script> Alex".into();
        for (name, ..) in BUILT_IN {
            let html = render(&built_in(name).expect("built in"), &content)?;
            assert!(html.contains("&lt;script&gt;"), "{name} escapes text");
            assert!(html.contains("Mar 2021 – Present"), "{name} shows dates");
            assert!(
                html.contains("Cut p99 latency by 80%"),
                "{name} shows bullets"
            );
            for text in [
                "Speaking",
                "Scaling Rust",
                "Systems meetup",
                "Jun 2024",
                "I consent",
            ] {
                assert!(html.contains(text), "{name} shows {text}");
            }
            assert!(
                html.contains(">github.com&#x2f;example<"),
                "{name} prints contact URL"
            );
            assert!(html.contains("@page"), "{name} inlines its stylesheet");
        }
        Ok(())
    }

    #[test]
    fn certification_issuer_is_only_hidden_for_whole_prefixes() -> Result<()> {
        let mut content = sample_content();
        content.certifications[0].name = "GitHub Advanced Security".into();
        content.certifications[0].issuer = "GitHub".into();
        for (name, ..) in BUILT_IN {
            let html = render(&built_in(name).unwrap(), &content)?;
            assert_eq!(html.matches("GitHub").count(), 1, "{name}");
            let mut distinct = content.clone();
            distinct.certifications[0].issuer = "Example Academy".into();
            let html = render(&built_in(name).unwrap(), &distinct)?;
            assert!(html.contains("Example Academy"), "{name}");
        }
        assert_eq!(content.certifications[0].issuer, "GitHub");
        assert!(show_issuer("Git", "GitHub Actions"));
        assert!(show_issuer("Example", "Working with Example"));
        assert!(!show_issuer("github", " GitHub: Actions"));
        assert!(!show_issuer(" ", "GitHub"));
        Ok(())
    }

    #[test]
    fn timeline_sidebar_order_and_footer() -> Result<()> {
        let mut content = sample_content();
        for title in ["Open Source", "Specializations"] {
            content.custom_sections.push(crate::ResumeCustomSection {
                title: title.into(),
                items: content.custom_sections[0].items.clone(),
            });
        }
        content.basics.footer_note = r#""</style><script>bad()</script>\"#.into();
        content.skills[0].skills.push("Go".into());
        let html = render(&built_in("timeline").unwrap(), &content)?;
        assert!(!html.contains("<script>"));
        assert!(html.contains("<template id=\"pdf-footer\">"));
        assert!(html.contains("&lt;script&gt;bad()"));
        assert!(html.contains("<li>Rust</li>"));
        assert!(html.contains("<li>Go</li>"));
        let headings = [
            "About me",
            "Specializations",
            "Programming",
            "Languages",
            "Open Source",
            "Projects",
            "Education",
            "Certificates",
            "Speaking",
        ];
        let positions = headings.map(|title| {
            let heading = format!("<h2>{title}</h2>");
            assert_eq!(html.matches(&heading).count(), 1, "{title}");
            html.find(&heading).unwrap()
        });
        assert!(positions.is_sorted());
        assert!(html.find("<aside>").unwrap() < positions[0]);
        assert!(html.contains("<code>Déjà Apply</code>"));
        assert!(html.contains("MCP server in Rust"));
        assert!(html.contains("<span>Tauri</span>"));
        assert!(page_note(&"a".repeat(600)).is_none());
        assert!(page_note("1\n2\n3\n4\n5").is_none());
        Ok(())
    }

    #[test]
    fn timeline_omits_empty_sections() -> Result<()> {
        let mut content = ResumeContent::default();
        content.skills.push(crate::SkillGroup::default());
        content.custom_sections.push(crate::ResumeCustomSection {
            title: "Empty".into(),
            ..Default::default()
        });
        let template = built_in("timeline").unwrap();
        assert!(!render(&template, &content)?.contains("<h2>"));

        content.projects = sample_content().projects;
        let html = render(&template, &content)?;
        assert!(!html.contains("<main>"));
        assert!(html.contains("<h2>Projects</h2>"));
        assert_eq!(html.matches("<h2>").count(), 1);
        Ok(())
    }

    #[test]
    fn own_templates_are_saved_listed_and_checked() -> Result<()> {
        let dir = tempfile::tempdir().expect("temp dir");
        let data = DataDir::at(dir.path());
        let mut mine = get(&data, "classic")?;
        mine.name = "mine".into();
        mine.built_in = false;
        save(&data, &mine)?;
        let names: Vec<_> = list(&data)?.into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["classic", "timeline", "mine"]);
        assert_eq!(get(&data, "mine")?.css, mine.css);

        let broken = Template {
            html: "{% if %}".into(),
            ..mine.clone()
        };
        assert!(matches!(save(&data, &broken), Err(Error::Template(_))));
        let built_in_name = Template {
            name: "classic".into(),
            ..mine.clone()
        };
        assert!(save(&data, &built_in_name).is_err());
        assert!(
            save(
                &data,
                &Template {
                    name: "../evil".into(),
                    ..mine
                }
            )
            .is_err()
        );

        delete(&data, "mine")?;
        assert_eq!(list(&data)?.len(), BUILT_IN.len());
        Ok(())
    }
}

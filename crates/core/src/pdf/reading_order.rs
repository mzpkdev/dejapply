//! Poppler uses page geometry by default. It can read across Timeline's columns
//! even when the PDF content stream keeps each job together.
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::{Resume, ResumeContent};

pub(crate) fn warning(resume: &Resume, path: &Path) -> Option<String> {
    if resume.template != "timeline" || resume.content.experience.is_empty() {
        return None;
    }
    let text = Command::new("pdftotext")
        .args(["-enc", "UTF-8"])
        .arg(path)
        .arg("-")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok());
    match text {
        Some(text) if !text.trim().is_empty() => check(&resume.content, &text),
        _ => Some("The Poppler check was unavailable. Timeline’s columns can mix job details in some systems. Use Classic for a single-column work history.".into()),
    }
}

fn normalize(text: &str) -> String {
    format!(
        " {} ",
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

// Ignore ambiguous matches, such as a company that appears in several roles.
fn locate(pages: &[String], value: &str) -> Option<(usize, usize)> {
    if value.trim().is_empty() {
        return None;
    }
    let needle = normalize(value);
    let mut found = None;
    for (page, text) in pages.iter().enumerate() {
        if let Some(offset) = text.find(&needle) {
            if found.is_some() || text[offset + 1..].contains(&needle) {
                return None;
            }
            found = Some((page + 1, offset));
        }
    }
    found
}

fn check(content: &ResumeContent, text: &str) -> Option<String> {
    let pages: Vec<_> = text.split('\x0c').map(normalize).collect();
    let sidebar: Vec<_> = content
        .custom_sections
        .iter()
        .flat_map(|section| &section.items)
        .flat_map(|item| [&item.title, &item.subtitle])
        .filter_map(|value| locate(&pages, value))
        .collect();
    let mut issues = BTreeSet::new();
    let mut previous = None;
    for job in &content.experience {
        let mut start: Option<(usize, usize)> = None;
        for value in [&job.company, &job.summary].into_iter().chain(&job.bullets) {
            let Some(point) = locate(&pages, value) else {
                continue;
            };
            if let Some(last) = previous
                && point < last
            {
                issues.insert(point.0);
            }
            previous = Some(point);
            // A sidebar at the end of one page is normal if a job flows onto
            // the next. Only flag intrusions between anchors on the same page.
            if let Some(first) = start
                && first < point
                && first.0 == point.0
                && sidebar.iter().any(|&item| first < item && item < point)
            {
                issues.insert(point.0);
            }
            start = Some(point);
        }
    }
    if issues.is_empty() {
        return None;
    }
    let label = if issues.len() == 1 { "page" } else { "pages" };
    let numbers = issues
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "Poppler read work history out of order or mixed in sidebar text on {label} {numbers}. Use Classic to keep job details together in a single column."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::sample_content;

    #[test]
    fn flags_reordered_employer_and_sidebar_text_only_on_affected_pages() {
        let content = sample_content();
        let ordered = "Header\x0cAcme\nPayments platform.\nCut p99 latency by 80%\nScaling Rust";
        assert_eq!(check(&content, ordered), None);
        for mixed in [
            "Header\x0cCut p99 latency by 80%\nAcme",
            "Header\x0cAcme\nScaling\nRust\nCut p99 latency by 80%",
            "Header\x0cAcme\nSystems meetup\nPayments platform.",
        ] {
            assert!(check(&content, mixed).unwrap().contains("page 2."));
        }
        let split = "Acme\nSystems meetup\x0cCut p99 latency by 80%";
        assert_eq!(check(&content, split), None);
    }

    #[test]
    fn ignores_repeated_or_missing_markers() {
        let content = sample_content();
        for ambiguous in [
            "Cut p99 latency by 80%\nAcme\nAcme",
            "Cut p99 latency by 80%\nAcme\x0cAcme",
            "Acme\nScaling Rust\nPayments platform.\nScaling Rust",
            "Just a header",
        ] {
            assert_eq!(check(&content, ambiguous), None);
        }
    }
}

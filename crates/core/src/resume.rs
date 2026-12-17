//! Resumes: tailored copies of profile content, rendered with an HTML + CSS template.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Link, Profile, ResumeFile};

/// What a resume prints. Built from the profile, then picked, reordered and reworded freely.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeContent {
    pub basics: ResumeBasics,
    pub experience: Vec<ResumeExperience>,
    pub skills: Vec<SkillGroup>,
    pub education: Vec<ResumeEducation>,
    pub certifications: Vec<ResumeCertification>,
    pub languages: Vec<ResumeLanguage>,
    pub projects: Vec<ResumeProject>,
    pub custom_sections: Vec<ResumeCustomSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeBasics {
    pub name: String,
    pub headline: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub links: Vec<Link>,
    pub summary: String,
    pub footer_note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeExperience {
    pub company: String,
    pub title: String,
    pub location: String,
    /// YYYY-MM or YYYY.
    pub start: String,
    /// Leave out for a current job.
    pub end: Option<String>,
    pub summary: String,
    pub bullets: Vec<String>,
    pub technologies: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct SkillGroup {
    pub category: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeEducation {
    pub institution: String,
    pub degree: String,
    pub field: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub details: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeCertification {
    pub name: String,
    pub issuer: String,
    pub issued: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeLanguage {
    pub language: String,
    pub level: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeProject {
    pub name: String,
    pub role: String,
    pub url: Option<String>,
    pub summary: String,
    pub bullets: Vec<String>,
    pub technologies: Vec<String>,
}

impl ResumeContent {
    /// Everything printable from the profile, in profile order. Private details and notes
    /// are left out.
    pub fn from_profile(profile: &Profile) -> Self {
        let b = &profile.basics;
        let bullets = |highlights: &[crate::Highlight]| -> Vec<String> {
            highlights
                .iter()
                .map(|h| h.bullet.trim().to_owned())
                .filter(|b| !b.is_empty())
                .collect()
        };
        let mut skills: Vec<SkillGroup> = Vec::new();
        for skill in &profile.skills {
            let category = if skill.category.trim().is_empty() {
                "Skills"
            } else {
                skill.category.trim()
            };
            match skills.iter_mut().find(|g| g.category == category) {
                Some(group) => group.skills.push(skill.name.clone()),
                None => skills.push(SkillGroup {
                    category: category.to_owned(),
                    skills: vec![skill.name.clone()],
                }),
            }
        }
        Self {
            basics: ResumeBasics {
                name: b.name.clone(),
                headline: b.headline.clone(),
                email: b.email.clone(),
                phone: b.phone.clone(),
                location: b.location.clone(),
                links: b.links.clone(),
                summary: b.summary.clone(),
                footer_note: b.footer_note.clone(),
            },
            experience: profile
                .experience
                .iter()
                .map(|e| ResumeExperience {
                    company: e.company.clone(),
                    title: e.title.clone(),
                    location: e.location.clone(),
                    start: e.start.clone(),
                    end: e.end.clone(),
                    summary: e.summary.clone(),
                    bullets: bullets(&e.highlights),
                    technologies: e.technologies.clone(),
                })
                .collect(),
            custom_sections: profile
                .custom_sections
                .iter()
                .map(|section| ResumeCustomSection {
                    title: section.title.clone(),
                    items: section
                        .items
                        .iter()
                        .map(|item| ResumeCustomSectionItem {
                            title: item.title.clone(),
                            subtitle: item.subtitle.clone(),
                            date: item.date.clone(),
                            url: item.url.clone(),
                        })
                        .collect(),
                })
                .collect(),
            skills,
            education: profile
                .education
                .iter()
                .map(|e| ResumeEducation {
                    institution: e.institution.clone(),
                    degree: e.degree.clone(),
                    field: e.field.clone(),
                    start: e.start.clone(),
                    end: e.end.clone(),
                    details: e.details.clone(),
                })
                .collect(),
            certifications: profile
                .certifications
                .iter()
                .map(|c| ResumeCertification {
                    name: c.name.clone(),
                    issuer: c.issuer.clone(),
                    issued: c.issued.clone(),
                    url: c.url.clone(),
                })
                .collect(),
            languages: profile
                .languages
                .iter()
                .map(|l| ResumeLanguage {
                    language: l.language.clone(),
                    level: l.level.clone(),
                })
                .collect(),
            projects: profile
                .projects
                .iter()
                .map(|p| ResumeProject {
                    name: p.name.clone(),
                    role: p.role.clone(),
                    url: p.url.clone(),
                    summary: p.summary.clone(),
                    bullets: bullets(&p.highlights),
                    technologies: p.technologies.clone(),
                })
                .collect(),
        }
    }
}

/// A resume built in the tracker.
#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Resume {
    pub id: i64,
    pub name: String,
    pub template: String,
    pub content: ResumeContent,
    pub created_at: String,
    pub updated_at: String,
    /// PDFs exported from this resume, newest first.
    pub exports: Vec<ResumeFile>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResumeSummary {
    pub id: i64,
    pub name: String,
    pub template: String,
    pub updated_at: String,
}

/// PDF content in stream order, with a separate advisory for Timeline exports.
#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct AtsText {
    pub text: String,
    /// Poppler found a possible ordering problem or could not run the check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading_order_warning: Option<String>,
}

/// A new resume. Without `content` it starts as a full copy of the profile.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct NewResume {
    /// What it's for, e.g. "Acme — Senior Rust Developer".
    pub name: String,
    /// Template name; defaults to "classic".
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub content: Option<ResumeContent>,
}

/// Changes to a resume. Fields left out stay as they are; `content` replaces the whole
/// content.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct ResumeUpdate {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub content: Option<ResumeContent>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TemplateInfo {
    pub name: String,
    /// Built-in templates ship with the app and can't be changed; copy one under a new name.
    pub built_in: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Template {
    pub name: String,
    /// Jinja-style HTML. The resume is available as `resume` (see ResumeContent), the
    /// stylesheet as `css`.
    pub html: String,
    pub css: String,
    #[serde(default)]
    pub built_in: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeCustomSection {
    pub title: String,
    pub items: Vec<ResumeCustomSectionItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ResumeCustomSectionItem {
    pub title: String,
    pub subtitle: String,
    pub date: Option<String>,
    pub url: Option<String>,
}

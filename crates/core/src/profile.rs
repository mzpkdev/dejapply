//! The profile: everything about you, in more detail than any resume shows. Resumes are
//! tailored copies of parts of it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Contract, WorkMode};

text_enum! {
    SkillLevel {
        Beginner => "beginner",
        Intermediate => "intermediate",
        Advanced => "advanced",
        Expert => "expert",
    }
}

text_enum! {
    /// The lists in a profile, for removing or reordering an item.
    ProfileSection {
        Experience => "experience",
        Skill => "skill",
        Education => "education",
        Certification => "certification",
        Language => "language",
        Project => "project",
        CustomSection => "customSection",
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Profile {
    pub basics: Basics,
    /// Most relevant or most recent first; resumes start in this order.
    pub experience: Vec<Experience>,
    pub skills: Vec<Skill>,
    pub education: Vec<Education>,
    pub certifications: Vec<Certification>,
    pub languages: Vec<LanguageSkill>,
    pub projects: Vec<Project>,
    pub custom_sections: Vec<CustomSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Basics {
    pub name: String,
    /// One line under the name, e.g. "Senior Backend Engineer".
    pub headline: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub links: Vec<Link>,
    /// Professional summary, ready to print.
    pub summary: String,
    /// Private context never printed: goals, preferences, constraints, salary expectations.
    pub notes: String,
    // Printable consent clause or other small note.
    pub footer_note: String,
}

/// Changes to the basics; fields left out stay as they are. `links` replaces the whole list.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BasicsPatch {
    pub name: Option<String>,
    pub headline: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub links: Option<Vec<Link>>,
    pub summary: Option<String>,
    pub footer_note: Option<String>,
    pub notes: Option<String>,
}

impl BasicsPatch {
    pub fn apply(self, basics: &mut Basics) {
        let set = |field: &mut String, value: Option<String>| {
            if let Some(value) = value {
                *field = value;
            }
        };
        set(&mut basics.name, self.name);
        set(&mut basics.headline, self.headline);
        set(&mut basics.email, self.email);
        set(&mut basics.phone, self.phone);
        set(&mut basics.location, self.location);
        set(&mut basics.summary, self.summary);
        set(&mut basics.footer_note, self.footer_note);
        set(&mut basics.notes, self.notes);
        if let Some(links) = self.links {
            basics.links = links;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Link {
    /// e.g. "LinkedIn", "GitHub", "Website".
    pub label: String,
    pub url: String,
}

/// An achievement: a printable bullet plus the full story behind it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Highlight {
    /// Resume-ready line, e.g. "Cut p99 latency of the order API from 900 ms to 120 ms".
    pub bullet: String,
    /// Private detail for tailoring: what you did, how, numbers, context. Never printed as is.
    pub details: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Experience {
    /// 0 to add a new entry.
    pub id: i64,
    pub company: String,
    pub title: String,
    pub location: String,
    pub work_mode: Option<WorkMode>,
    pub contract: Option<Contract>,
    /// YYYY-MM or YYYY.
    pub start: String,
    /// YYYY-MM or YYYY; leave out while it's your current job.
    pub end: Option<String>,
    /// Printable one- or two-sentence description of the role.
    pub summary: String,
    /// Private detail: team, product, scale, responsibilities, why you left.
    pub details: String,
    pub highlights: Vec<Highlight>,
    pub technologies: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Skill {
    /// 0 to add a new entry.
    pub id: i64,
    pub name: String,
    /// Group shown on resumes, e.g. "Languages", "Frameworks", "Cloud", "Practices".
    pub category: String,
    pub level: Option<SkillLevel>,
    /// Years of hands-on use.
    pub years: Option<u8>,
    /// Year last used, YYYY.
    pub last_used: Option<String>,
    /// Private detail: where and how you used it.
    pub notes: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Education {
    /// 0 to add a new entry.
    pub id: i64,
    pub institution: String,
    /// e.g. "MSc", "BEng".
    pub degree: String,
    pub field: String,
    /// YYYY-MM or YYYY.
    pub start: Option<String>,
    pub end: Option<String>,
    /// Thesis, honours, relevant courses.
    pub details: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Certification {
    /// 0 to add a new entry.
    pub id: i64,
    pub name: String,
    pub issuer: String,
    /// YYYY-MM or YYYY.
    pub issued: Option<String>,
    pub url: Option<String>,
    pub details: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LanguageSkill {
    /// 0 to add a new entry.
    pub id: i64,
    pub language: String,
    /// e.g. "Native", "C1".
    pub level: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Project {
    /// 0 to add a new entry.
    pub id: i64,
    pub name: String,
    pub role: String,
    pub url: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub summary: String,
    pub details: String,
    pub highlights: Vec<Highlight>,
    pub technologies: Vec<String>,
}

/// One entry of a profile list, tagged with its section. An `id` of 0 adds it; an existing
/// id replaces that entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "section", rename_all = "camelCase")]
#[ts(export)]
pub enum ProfileItem {
    Experience(Experience),
    Skill(Skill),
    Education(Education),
    Certification(Certification),
    Language(LanguageSkill),
    Project(Project),
    CustomSection(CustomSection),
}

impl ProfileItem {
    pub fn section(&self) -> ProfileSection {
        match self {
            Self::Experience(_) => ProfileSection::Experience,
            Self::Skill(_) => ProfileSection::Skill,
            Self::Education(_) => ProfileSection::Education,
            Self::Certification(_) => ProfileSection::Certification,
            Self::Language(_) => ProfileSection::Language,
            Self::Project(_) => ProfileSection::Project,
            Self::CustomSection(_) => ProfileSection::CustomSection,
        }
    }

    pub fn id(&self) -> i64 {
        match self {
            Self::Experience(item) => item.id,
            Self::Skill(item) => item.id,
            Self::Education(item) => item.id,
            Self::Certification(item) => item.id,
            Self::Language(item) => item.id,
            Self::Project(item) => item.id,
            Self::CustomSection(item) => item.id,
        }
    }
}

/// A user-named list, e.g. courses, speaking or specializations. Set id to 0 to add one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct CustomSection {
    pub id: i64,
    pub title: String,
    pub items: Vec<CustomSectionItem>,
}

/// The date can be a year or a free-form range. Details are private and stay in the profile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct CustomSectionItem {
    pub title: String,
    pub subtitle: String,
    pub date: Option<String>,
    pub url: Option<String>,
    pub details: String,
}

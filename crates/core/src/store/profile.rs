use rusqlite::{OptionalExtension, TransactionBehavior};

use super::Store;
use crate::time::{now, optional_year_month, year_month};
use crate::{
    Basics, BasicsPatch, Certification, CustomSection, CustomSectionItem, Education, Error,
    Experience, Highlight, LanguageSkill, Link, Profile, ProfileItem, ProfileSection, Project,
    Result, Skill,
};

impl Store {
    pub fn profile(&self) -> Result<Profile> {
        let data: Option<String> = self
            .conn
            .query_row("SELECT data FROM profile WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(data
            .map(|d| serde_json::from_str(&d))
            .transpose()?
            .unwrap_or_default())
    }

    pub fn update_profile_basics(&mut self, basics: Basics) -> Result<Profile> {
        self.edit_profile(|profile| {
            profile.basics = clean_basics(basics);
            Ok(profile.clone())
        })
    }

    /// Changes only the basics fields given.
    pub fn patch_profile_basics(&mut self, patch: BasicsPatch) -> Result<Profile> {
        self.edit_profile(|profile| {
            let mut basics = profile.basics.clone();
            patch.apply(&mut basics);
            profile.basics = clean_basics(basics);
            Ok(profile.clone())
        })
    }

    /// Adds the item when its id is 0, else replaces the item with that id. Returns it with
    /// its id.
    pub fn save_profile_item(&mut self, item: ProfileItem) -> Result<ProfileItem> {
        self.edit_profile(|p| save_item(p, clean_item(item)?, false))
    }

    /// Saves an ordered batch atomically. New entries append in input order within each
    /// section. Exact normalized entries with id 0 reuse their existing ids on retry.
    /// Existing entries keep their position. One batch may address each target only once.
    pub fn save_profile_items(&mut self, items: Vec<ProfileItem>) -> Result<Vec<ProfileItem>> {
        if items.is_empty() {
            return Err(Error::invalid("items must contain at least one entry"));
        }
        let mut items = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                clean_item(item).map_err(|error| Error::invalid(format!("items[{index}]: {error}")))
            })
            .collect::<Result<Vec<_>>>()?;
        self.edit_profile(|p| {
            // Resolve replacements first so a new entry cannot supply an explicit id,
            // and matching sees the same contents on the first attempt and on retry.
            let mut targets = Vec::new();
            for replacing in [true, false] {
                for (index, item) in items.iter_mut().enumerate() {
                    if (item.id() != 0) != replacing {
                        continue;
                    }
                    *item = save_item(p, item.clone(), true)
                        .map_err(|error| Error::invalid(format!("items[{index}]: {error}")))?;
                    let target = (item.section(), item.id());
                    if targets.contains(&target) {
                        return Err(Error::invalid(format!(
                            "items[{index}] repeats {} {} in the same batch",
                            target.0.as_str(),
                            target.1
                        )));
                    }
                    targets.push(target);
                }
            }
            Ok(items)
        })
    }

    pub fn delete_profile_item(&mut self, section: ProfileSection, id: i64) -> Result<()> {
        self.edit_profile(|p| on_section!(p, section, remove(id)))
    }

    /// Moves an item to position `to` (0-based) within its list.
    pub fn move_profile_item(&mut self, section: ProfileSection, id: i64, to: usize) -> Result<()> {
        self.edit_profile(|p| on_section!(p, section, reorder(id, to)))
    }

    /// Reads, changes and writes the profile in one write transaction, so the app and the
    /// MCP server never overwrite each other's edits.
    fn edit_profile<T>(&mut self, edit: impl FnOnce(&mut Profile) -> Result<T>) -> Result<T> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let data: Option<String> = tx
            .query_row("SELECT data FROM profile WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        let mut profile: Profile = data
            .map(|d| serde_json::from_str(&d))
            .transpose()?
            .unwrap_or_default();
        let result = edit(&mut profile)?;
        tx.execute(
            "INSERT INTO profile (id, data, updated_at) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET data = excluded.data, updated_at = excluded.updated_at",
            (serde_json::to_string(&profile)?, now()),
        )?;
        tx.commit()?;
        Ok(result)
    }
}

/// Runs a generic list operation on the list a section names.
macro_rules! on_section {
    ($profile:expr, $section:expr, $op:ident ( $($arg:expr),* )) => {
        match $section {
            ProfileSection::Experience => $op(&mut $profile.experience, $($arg),*),
            ProfileSection::Skill => $op(&mut $profile.skills, $($arg),*),
            ProfileSection::Education => $op(&mut $profile.education, $($arg),*),
            ProfileSection::Certification => $op(&mut $profile.certifications, $($arg),*),
            ProfileSection::Language => $op(&mut $profile.languages, $($arg),*),
            ProfileSection::Project => $op(&mut $profile.projects, $($arg),*),
            ProfileSection::CustomSection => $op(&mut $profile.custom_sections, $($arg),*),
        }
    };
}
use on_section;

fn clean_item(item: ProfileItem) -> Result<ProfileItem> {
    Ok(match item {
        ProfileItem::Experience(item) => ProfileItem::Experience(clean_experience(item)?),
        ProfileItem::Skill(item) => ProfileItem::Skill(clean_skill(item)?),
        ProfileItem::Education(item) => ProfileItem::Education(clean_education(item)?),
        ProfileItem::Certification(item) => ProfileItem::Certification(clean_certification(item)?),
        ProfileItem::Language(item) => ProfileItem::Language(clean_language(item)?),
        ProfileItem::Project(item) => ProfileItem::Project(clean_project(item)?),
        ProfileItem::CustomSection(item) => ProfileItem::CustomSection(clean_custom_section(item)?),
    })
}

fn save_item(profile: &mut Profile, item: ProfileItem, reuse: bool) -> Result<ProfileItem> {
    Ok(match item {
        ProfileItem::Experience(item) => {
            ProfileItem::Experience(save(&mut profile.experience, item, reuse)?)
        }
        ProfileItem::Skill(item) => ProfileItem::Skill(save(&mut profile.skills, item, reuse)?),
        ProfileItem::Education(item) => {
            ProfileItem::Education(save(&mut profile.education, item, reuse)?)
        }
        ProfileItem::Certification(item) => {
            ProfileItem::Certification(save(&mut profile.certifications, item, reuse)?)
        }
        ProfileItem::Language(item) => {
            ProfileItem::Language(save(&mut profile.languages, item, reuse)?)
        }
        ProfileItem::Project(item) => {
            ProfileItem::Project(save(&mut profile.projects, item, reuse)?)
        }
        ProfileItem::CustomSection(item) => {
            ProfileItem::CustomSection(save(&mut profile.custom_sections, item, reuse)?)
        }
    })
}

fn save<T: Item + PartialEq>(list: &mut Vec<T>, mut item: T, reuse: bool) -> Result<T> {
    if reuse && item.id() == 0 {
        for existing in list.iter() {
            item.set_id(existing.id());
            if item == *existing {
                return Ok(existing.clone());
            }
        }
        item.set_id(0);
    }
    upsert(list, item)
}

trait Item: Clone {
    const WHAT: &'static str;
    fn id(&self) -> i64;
    fn set_id(&mut self, id: i64);
}

macro_rules! item {
    ($($ty:ty => $what:literal),+ $(,)?) => {$(
        impl Item for $ty {
            const WHAT: &'static str = $what;
            fn id(&self) -> i64 { self.id }
            fn set_id(&mut self, id: i64) { self.id = id; }
        }
    )+};
}
item! {
    Experience => "experience",
    Skill => "skill",
    Education => "education",
    Certification => "certification",
    LanguageSkill => "language",
    Project => "project",
    CustomSection => "custom section",
}

fn upsert<T: Item>(list: &mut Vec<T>, mut item: T) -> Result<T> {
    if item.id() == 0 {
        item.set_id(list.iter().map(Item::id).max().unwrap_or(0) + 1);
        list.push(item.clone());
    } else {
        let id = item.id();
        let slot = list
            .iter_mut()
            .find(|i| i.id() == id)
            .ok_or(Error::NotFound { what: T::WHAT, id })?;
        *slot = item.clone();
    }
    Ok(item)
}

fn position<T: Item>(list: &[T], id: i64) -> Result<usize> {
    list.iter()
        .position(|i| i.id() == id)
        .ok_or(Error::NotFound { what: T::WHAT, id })
}

fn remove<T: Item>(list: &mut Vec<T>, id: i64) -> Result<()> {
    let index = position(list, id)?;
    list.remove(index);
    Ok(())
}

fn reorder<T: Item>(list: &mut Vec<T>, id: i64, to: usize) -> Result<()> {
    let index = position(list, id)?;
    let item = list.remove(index);
    list.insert(to.min(list.len()), item);
    Ok(())
}

fn text(value: String) -> String {
    value.trim().to_owned()
}

fn opt(value: Option<String>) -> Option<String> {
    value.map(text).filter(|v| !v.is_empty())
}

fn required(value: String, field: &str) -> Result<String> {
    let value = text(value);
    if value.is_empty() {
        Err(Error::invalid(format!("{field} is required")))
    } else {
        Ok(value)
    }
}

/// Trimmed, without blanks or repeats, in the given order.
fn list(values: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for value in values.into_iter().map(text) {
        if !value.is_empty() && !out.iter().any(|v| v.eq_ignore_ascii_case(&value)) {
            out.push(value);
        }
    }
    out
}

fn highlights(values: Vec<Highlight>) -> Vec<Highlight> {
    values
        .into_iter()
        .map(|h| Highlight {
            bullet: text(h.bullet),
            details: text(h.details),
        })
        .filter(|h| !h.bullet.is_empty() || !h.details.is_empty())
        .collect()
}

fn clean_basics(b: Basics) -> Basics {
    Basics {
        name: text(b.name),
        headline: text(b.headline),
        email: text(b.email),
        phone: text(b.phone),
        location: text(b.location),
        links: b
            .links
            .into_iter()
            .map(|l| Link {
                label: text(l.label),
                url: text(l.url),
            })
            .filter(|l| !l.url.is_empty())
            .collect(),
        summary: text(b.summary),
        footer_note: text(b.footer_note),
        notes: text(b.notes),
    }
}

fn clean_experience(e: Experience) -> Result<Experience> {
    Ok(Experience {
        id: e.id,
        company: required(e.company, "company")?,
        title: required(e.title, "title")?,
        location: text(e.location),
        work_mode: e.work_mode,
        contract: e.contract,
        start: year_month(&e.start, "start")?,
        end: optional_year_month(e.end, "end")?,
        summary: text(e.summary),
        details: text(e.details),
        highlights: highlights(e.highlights),
        technologies: list(e.technologies),
    })
}

fn clean_skill(s: Skill) -> Result<Skill> {
    let last_used = opt(s.last_used);
    if let Some(year) = &last_used
        && !(year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::invalid(format!(
            "lastUsed must be a year, YYYY, got {year:?}"
        )));
    }
    Ok(Skill {
        id: s.id,
        name: required(s.name, "name")?,
        category: text(s.category),
        level: s.level,
        years: s.years,
        last_used,
        notes: text(s.notes),
    })
}

fn clean_education(e: Education) -> Result<Education> {
    Ok(Education {
        id: e.id,
        institution: required(e.institution, "institution")?,
        degree: text(e.degree),
        field: text(e.field),
        start: optional_year_month(e.start, "start")?,
        end: optional_year_month(e.end, "end")?,
        details: text(e.details),
    })
}

fn clean_certification(c: Certification) -> Result<Certification> {
    Ok(Certification {
        id: c.id,
        name: required(c.name, "name")?,
        issuer: text(c.issuer),
        issued: optional_year_month(c.issued, "issued")?,
        url: opt(c.url),
        details: text(c.details),
    })
}

fn clean_language(l: LanguageSkill) -> Result<LanguageSkill> {
    Ok(LanguageSkill {
        id: l.id,
        language: required(l.language, "language")?,
        level: text(l.level),
    })
}

fn clean_project(p: Project) -> Result<Project> {
    Ok(Project {
        id: p.id,
        name: required(p.name, "name")?,
        role: text(p.role),
        url: opt(p.url),
        start: optional_year_month(p.start, "start")?,
        end: optional_year_month(p.end, "end")?,
        summary: text(p.summary),
        details: text(p.details),
        highlights: highlights(p.highlights),
        technologies: list(p.technologies),
    })
}

fn clean_custom_section(section: CustomSection) -> Result<CustomSection> {
    Ok(CustomSection {
        id: section.id,
        title: required(section.title, "title")?,
        items: section
            .items
            .into_iter()
            .map(|item| {
                Ok(CustomSectionItem {
                    title: required(item.title, "item title")?,
                    subtitle: text(item.subtitle),
                    date: opt(item.date),
                    url: opt(item.url),
                    details: text(item.details),
                })
            })
            .collect::<Result<_>>()?,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;

    fn job(company: &str) -> ProfileItem {
        ProfileItem::Experience(Experience {
            company: company.into(),
            title: "Engineer".into(),
            start: "2021-03".into(),
            highlights: vec![
                Highlight {
                    bullet: " Shipped X ".into(),
                    details: "Long story".into(),
                },
                Highlight::default(),
            ],
            technologies: vec!["Rust".into(), " rust".into(), "".into(), "Go".into()],
            ..Default::default()
        })
    }

    fn skill(name: &str) -> ProfileItem {
        ProfileItem::Skill(Skill {
            name: name.into(),
            ..Default::default()
        })
    }

    #[test]
    fn batch_keeps_import_order_and_reuses_ids_on_normalized_retry() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let items: Vec<_> = (0..49).map(|i| skill(&format!(" Skill {i} "))).collect();
        let saved = store.save_profile_items(items.clone())?;
        assert_eq!(
            saved.iter().map(ProfileItem::id).collect::<Vec<_>>(),
            (1..=49).collect::<Vec<_>>()
        );
        assert_eq!(store.save_profile_items(items)?, saved);
        let profile = store.profile()?;
        assert_eq!(profile.skills.len(), 49);
        assert_eq!(
            profile
                .skills
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>(),
            (0..49).map(|i| format!("Skill {i}")).collect::<Vec<_>>()
        );
        let resume = crate::ResumeContent::from_profile(&profile);
        assert_eq!(
            resume.skills[0].skills,
            profile
                .skills
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
        );
        // Same name with different private details is a distinct entry, not an update.
        let other = ProfileItem::Skill(Skill {
            name: "Skill 0".into(),
            notes: "Different context".into(),
            ..Default::default()
        });
        assert_eq!(store.save_profile_items(vec![other])?[0].id(), 50);
        assert_eq!(store.profile()?.skills[0].notes, "");
        Ok(())
    }

    #[test]
    fn batch_mixes_sections_and_keeps_replacements_in_place() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let items = vec![
            skill("Rust"),
            job("Acme"),
            skill("Go"),
            ProfileItem::Education(Education {
                institution: "University".into(),
                ..Default::default()
            }),
            ProfileItem::Certification(Certification {
                name: "Certified".into(),
                ..Default::default()
            }),
            ProfileItem::Language(LanguageSkill {
                language: "Polish".into(),
                ..Default::default()
            }),
            ProfileItem::Project(Project {
                name: "Project".into(),
                ..Default::default()
            }),
            ProfileItem::CustomSection(CustomSection {
                title: "Speaking".into(),
                ..Default::default()
            }),
        ];
        let saved = store.save_profile_items(items.clone())?;
        assert_eq!(
            saved.iter().map(ProfileItem::section).collect::<Vec<_>>(),
            items.iter().map(ProfileItem::section).collect::<Vec<_>>()
        );
        assert_eq!(
            saved.iter().map(ProfileItem::id).collect::<Vec<_>>(),
            [1, 1, 2, 1, 1, 1, 1, 1]
        );
        assert_eq!(store.save_profile_items(items)?, saved);
        let updates = vec![
            ProfileItem::Skill(Skill {
                id: 2,
                name: "Golang".into(),
                ..Default::default()
            }),
            skill("Python"),
            ProfileItem::Skill(Skill {
                id: 1,
                name: "Rust language".into(),
                ..Default::default()
            }),
        ];
        let updated = store.save_profile_items(updates.clone())?;
        assert_eq!(
            updated.iter().map(ProfileItem::id).collect::<Vec<_>>(),
            [2, 3, 1]
        );
        assert_eq!(store.save_profile_items(updates)?, updated);
        assert_eq!(
            store
                .profile()?
                .skills
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>(),
            ["Rust language", "Golang", "Python"]
        );
        Ok(())
    }

    #[test]
    fn batch_validation_conflicts_and_missing_targets_roll_back() -> Result<()> {
        let (_dir, mut store) = temp_store();
        store.save_profile_item(skill("Rust"))?;
        let before = store.profile()?;
        let update = ProfileItem::Skill(Skill {
            id: 1,
            name: "Updated".into(),
            ..Default::default()
        });
        let missing = ProfileItem::Skill(Skill {
            id: 2,
            name: "Missing".into(),
            ..Default::default()
        });
        let invalid = ProfileItem::Experience(Experience {
            company: "Acme".into(),
            title: "Engineer".into(),
            start: "invalid".into(),
            ..Default::default()
        });
        for items in [
            vec![update.clone(), skill("Go"), invalid],
            vec![skill("Go"), missing],
            vec![update.clone(), update.clone()],
            vec![update.clone(), skill("Updated")],
            vec![skill("Updated"), update],
            vec![],
            vec![skill("Go"), skill("Go")],
            vec![ProfileItem::Skill(Skill {
                id: -1,
                name: "Negative".into(),
                ..Default::default()
            })],
        ] {
            assert!(store.save_profile_items(items).is_err());
            assert_eq!(store.profile()?, before);
        }
        Ok(())
    }

    #[test]
    fn custom_sections_round_trip_and_keep_details_private() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let section = CustomSection {
            title: " Speaking ".into(),
            items: vec![CustomSectionItem {
                title: " Rust in production ".into(),
                subtitle: "Local meetup".into(),
                date: Some(" 2024–2025 ".into()),
                url: Some(" https://example.com/talk ".into()),
                details: "Private preparation notes".into(),
            }],
            ..Default::default()
        };
        let ProfileItem::CustomSection(first) =
            store.save_profile_item(ProfileItem::CustomSection(section.clone()))?
        else {
            panic!()
        };
        assert_eq!(first.id, 1);
        assert_eq!(first.title, "Speaking");
        assert_eq!(first.items[0].title, "Rust in production");
        assert_eq!(first.items[0].date.as_deref(), Some("2024–2025"));
        assert_eq!(
            first.items[0].url.as_deref(),
            Some("https://example.com/talk")
        );
        store.save_profile_item(ProfileItem::CustomSection(CustomSection {
            title: "Courses".into(),
            ..section
        }))?;
        store.save_profile_item(ProfileItem::CustomSection(CustomSection {
            title: "Public speaking".into(),
            ..first.clone()
        }))?;
        assert_eq!(store.profile()?.custom_sections.len(), 2);
        assert_eq!(store.profile()?.custom_sections[0].title, "Public speaking");
        store.move_profile_item(ProfileSection::CustomSection, 2, 0)?;
        assert_eq!(store.profile()?.custom_sections[0].title, "Courses");

        store.patch_profile_basics(BasicsPatch {
            footer_note: Some(" Consent note ".into()),
            ..Default::default()
        })?;
        let content = crate::ResumeContent::from_profile(&store.profile()?);
        assert_eq!(content.basics.footer_note, "Consent note");
        assert_eq!(
            content.custom_sections[1].items[0].title,
            "Rust in production"
        );
        let json = serde_json::to_string(&content)?;
        assert!(!json.contains("Private preparation"));
        assert!(!json.contains("\"details\""));
        store.delete_profile_item(ProfileSection::CustomSection, 1)?;
        assert_eq!(store.profile()?.custom_sections.len(), 1);
        assert!(matches!(
            store.save_profile_item(ProfileItem::CustomSection(first)),
            Err(Error::NotFound { .. })
        ));
        assert!(matches!(
            store.save_profile_item(ProfileItem::CustomSection(CustomSection::default())),
            Err(Error::Invalid(_))
        ));
        Ok(())
    }

    #[test]
    fn old_profile_and_resume_json_load_with_new_defaults() -> Result<()> {
        let profile: Profile = serde_json::from_str(r#"{"basics":{"name":"Alex"},"projects":[]}"#)?;
        assert_eq!(profile.basics.footer_note, "");
        assert!(profile.custom_sections.is_empty());
        let content: crate::ResumeContent = serde_json::from_str(r#"{"basics":{"name":"Alex"}}"#)?;
        assert_eq!(content.basics.footer_note, "");
        assert!(content.custom_sections.is_empty());
        Ok(())
    }

    #[test]
    fn items_get_ids_and_are_cleaned() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let ProfileItem::Experience(first) = store.save_profile_item(job("Acme"))? else {
            panic!()
        };
        let ProfileItem::Experience(second) = store.save_profile_item(job("Globex"))? else {
            panic!()
        };
        assert_eq!((first.id, second.id), (1, 2));
        assert_eq!(first.highlights.len(), 1);
        assert_eq!(first.highlights[0].bullet, "Shipped X");
        assert_eq!(first.technologies, ["Rust", "Go"]);

        let renamed = Experience {
            title: "Staff Engineer".into(),
            ..first
        };
        store.save_profile_item(ProfileItem::Experience(renamed))?;
        let profile = store.profile()?;
        assert_eq!(profile.experience[0].title, "Staff Engineer");
        assert_eq!(profile.experience.len(), 2);
        Ok(())
    }

    #[test]
    fn reorder_and_delete() -> Result<()> {
        let (_dir, mut store) = temp_store();
        for company in ["A", "B", "C"] {
            store.save_profile_item(job(company))?;
        }
        store.move_profile_item(ProfileSection::Experience, 3, 0)?;
        store.delete_profile_item(ProfileSection::Experience, 1)?;
        let order: Vec<_> = store
            .profile()?
            .experience
            .into_iter()
            .map(|e| e.company)
            .collect();
        assert_eq!(order, ["C", "B"]);
        assert!(matches!(
            store.delete_profile_item(ProfileSection::Skill, 9),
            Err(Error::NotFound { what: "skill", .. })
        ));
        Ok(())
    }

    #[test]
    fn validation() {
        let (_dir, mut store) = temp_store();
        let bad_date = ProfileItem::Experience(Experience {
            company: "A".into(),
            title: "B".into(),
            start: "March 2021".into(),
            ..Default::default()
        });
        assert!(matches!(
            store.save_profile_item(bad_date),
            Err(Error::Invalid(_))
        ));
        let no_name = ProfileItem::Skill(Skill::default());
        assert!(matches!(
            store.save_profile_item(no_name),
            Err(Error::Invalid(_))
        ));
        let missing = ProfileItem::Skill(Skill {
            id: 7,
            name: "Rust".into(),
            ..Default::default()
        });
        assert!(matches!(
            store.save_profile_item(missing),
            Err(Error::NotFound { .. })
        ));
    }

    #[test]
    fn basics_round_trip() -> Result<()> {
        let (_dir, mut store) = temp_store();
        assert_eq!(store.profile()?, Profile::default());
        store.update_profile_basics(Basics {
            name: " Alex ".into(),
            links: vec![
                Link {
                    label: "GitHub".into(),
                    url: "https://github.com/a".into(),
                },
                Link::default(),
            ],
            ..Default::default()
        })?;
        let basics = store.profile()?.basics;
        assert_eq!(basics.name, "Alex");
        assert_eq!(basics.links.len(), 1);

        let patch = BasicsPatch {
            headline: Some("Engineer".into()),
            ..Default::default()
        };
        let basics = store.patch_profile_basics(patch)?.basics;
        assert_eq!(
            (basics.name.as_str(), basics.headline.as_str()),
            ("Alex", "Engineer")
        );
        Ok(())
    }
}

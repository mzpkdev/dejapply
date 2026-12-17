use std::path::Path;

use rusqlite::{OptionalExtension, named_params};

use super::Store;
use super::resume_files::{Export, sha256_hex};
use crate::templates::{self, DEFAULT_TEMPLATE};
use crate::time::now;
use crate::{
    AtsText, Error, NewResume, Result, Resume, ResumeContent, ResumeFile, ResumeSummary,
    ResumeUpdate, Template, TemplateInfo,
};

impl Store {
    pub fn list_resumes(&self) -> Result<Vec<ResumeSummary>> {
        let mut statement = self.conn.prepare(
            "SELECT id, name, template, updated_at FROM resumes ORDER BY updated_at DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(ResumeSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                template: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn resume(&self, id: i64) -> Result<Resume> {
        let (name, template, content, created_at, updated_at): (
            String,
            String,
            String,
            String,
            String,
        ) = self
            .conn
            .query_row(
                "SELECT name, template, content, created_at, updated_at FROM resumes WHERE id = ?",
                [id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()?
            .ok_or(Error::NotFound { what: "resume", id })?;
        Ok(Resume {
            id,
            name,
            template,
            content: serde_json::from_str(&content)?,
            created_at,
            updated_at,
            exports: self.resume_exports(id)?,
        })
    }

    /// Creates a resume; without content it copies everything printable from the profile.
    pub fn create_resume(&mut self, new: NewResume) -> Result<Resume> {
        let name = new.name.trim().to_owned();
        if name.is_empty() {
            return Err(Error::invalid("name is required"));
        }
        let template = new
            .template
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty());
        let template = template.unwrap_or_else(|| DEFAULT_TEMPLATE.to_owned());
        self.template(&template)?;
        let content = match new.content {
            Some(content) => content,
            None => ResumeContent::from_profile(&self.profile()?),
        };
        let at = now();
        self.conn.execute(
            "INSERT INTO resumes (name, template, content, created_at, updated_at)
             VALUES (:name, :template, :content, :at, :at)",
            named_params! {
                ":name": name,
                ":template": template,
                ":content": serde_json::to_string(&content)?,
                ":at": at,
            },
        )?;
        self.resume(self.conn.last_insert_rowid())
    }

    pub fn update_resume(&mut self, id: i64, update: ResumeUpdate) -> Result<Resume> {
        let current = self.resume(id)?;
        let name = update
            .name
            .map(|n| n.trim().to_owned())
            .unwrap_or(current.name);
        if name.is_empty() {
            return Err(Error::invalid("name can't be empty"));
        }
        let template = update.template.unwrap_or(current.template);
        self.template(&template)?;
        let content = update.content.unwrap_or(current.content);
        self.conn.execute(
            "UPDATE resumes SET name = :name, template = :template, content = :content,
               updated_at = :at WHERE id = :id",
            named_params! {
                ":id": id,
                ":name": name,
                ":template": template,
                ":content": serde_json::to_string(&content)?,
                ":at": now(),
            },
        )?;
        self.resume(id)
    }

    /// Deletes a resume. PDFs exported from it stay, so applications keep what was sent.
    pub fn delete_resume(&mut self, id: i64) -> Result<()> {
        match self
            .conn
            .execute("DELETE FROM resumes WHERE id = ?", [id])?
        {
            0 => Err(Error::NotFound { what: "resume", id }),
            _ => Ok(()),
        }
    }

    /// Renders content with a template to a full HTML document, e.g. for a preview.
    pub fn render_resume(&self, content: &ResumeContent, template: &str) -> Result<String> {
        templates::render(&self.template(template)?, content)
    }

    /// Renders a resume to PDF and stores it as a resume file that remembers its resume.
    /// Exporting unchanged HTML again returns the earlier PDF: browsers stamp each PDF with its
    /// creation time, so a fresh print would be stored as a new file every time.
    pub fn export_resume_pdf(&mut self, id: i64) -> Result<ResumeFile> {
        let resume = self.resume(id)?;
        self.export_saved_resume(&resume)
    }

    fn export_saved_resume(&mut self, resume: &Resume) -> Result<ResumeFile> {
        let id = resume.id;
        let html = self.render_resume(&resume.content, &resume.template)?;
        let html_sha256 = sha256_hex(html.as_bytes());
        if let Some(earlier) = self.export_of(id, &html_sha256)? {
            return Ok(earlier);
        }
        let pdf = crate::pdf::html_to_pdf(&html)?;
        let file_name = format!("{}.pdf", file_stem(&resume.basics_name_or(&resume.name)));
        let export = Export {
            resume_id: id,
            html_sha256: &html_sha256,
        };
        let file_id = self.store_file_bytes(
            &pdf,
            &file_name,
            &format!("resume #{id}"),
            Some(&resume.name),
            Some(export),
        )?;
        self.resume_file(file_id)
    }

    /// Exports the current saved resume (reusing its cached PDF) and extracts parser text.
    pub fn resume_ats_text(&mut self, id: i64) -> Result<AtsText> {
        let resume = self.resume(id)?;
        let file = self.export_saved_resume(&resume)?;
        let path = Path::new(&file.path);
        Ok(AtsText {
            text: crate::pdf::extract_text(path)?,
            reading_order_warning: crate::pdf::reading_order::warning(&resume, path),
        })
    }

    pub fn list_templates(&self) -> Result<Vec<TemplateInfo>> {
        templates::list(&self.data_dir)
    }

    pub fn template(&self, name: &str) -> Result<Template> {
        templates::get(&self.data_dir, name)
    }

    /// Saves one of your templates; it must render before it is saved.
    pub fn save_template(&self, template: &Template) -> Result<()> {
        templates::save(&self.data_dir, template)
    }

    pub fn delete_template(&self, name: &str) -> Result<()> {
        let used: i64 = self.conn.query_row(
            "SELECT count(*) FROM resumes WHERE template = ?",
            [name],
            |row| row.get(0),
        )?;
        if used > 0 {
            return Err(Error::invalid(format!(
                "{used} resume(s) use template {name:?}"
            )));
        }
        templates::delete(&self.data_dir, name)
    }
}

impl Resume {
    /// "Alex Example - Acme Senior Rust" style file names read well in an inbox.
    fn basics_name_or(&self, fallback: &str) -> String {
        match self.content.basics.name.trim() {
            "" => fallback.to_owned(),
            person => format!("{person} - {}", self.name),
        }
    }
}

/// A file name stem without path separators or characters file systems dislike.
fn file_stem(name: &str) -> String {
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_.,()".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let stem = stem.trim().trim_matches('.').to_owned();
    if stem.is_empty() {
        "resume".to_owned()
    } else {
        stem
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;
    use crate::{Basics, Experience, Highlight, ProfileItem, Skill};

    #[test]
    fn new_resume_copies_printable_profile() -> Result<()> {
        let (_dir, mut store) = temp_store();
        store.update_profile_basics(Basics {
            name: "Alex".into(),
            summary: "Builds things".into(),
            notes: "private".into(),
            ..Default::default()
        })?;
        store.save_profile_item(ProfileItem::Experience(Experience {
            company: "Acme".into(),
            title: "Engineer".into(),
            start: "2021".into(),
            details: "private details".into(),
            highlights: vec![Highlight {
                bullet: "Did X".into(),
                details: "how".into(),
            }],
            ..Default::default()
        }))?;
        for (name, category) in [("Rust", "Languages"), ("Go", "Languages"), ("Kafka", "")] {
            store.save_profile_item(ProfileItem::Skill(Skill {
                name: name.into(),
                category: category.into(),
                ..Default::default()
            }))?;
        }

        let resume = store.create_resume(NewResume {
            name: "Acme".into(),
            ..Default::default()
        })?;
        assert_eq!(resume.template, "classic");
        let c = &resume.content;
        assert_eq!(c.basics.name, "Alex");
        assert_eq!(c.experience[0].bullets, ["Did X"]);
        assert_eq!(c.skills.len(), 2);
        assert_eq!(c.skills[0].skills, ["Rust", "Go"]);
        assert_eq!(c.skills[1].category, "Skills");
        let json = serde_json::to_string(c)?;
        assert!(
            !json.contains("private"),
            "private notes never reach a resume"
        );
        Ok(())
    }

    #[test]
    fn first_save_uses_the_edited_content_instead_of_copying_the_profile() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let content = crate::templates::sample_content();
        let saved = store.create_resume(NewResume {
            name: "Tailored CV".into(),
            template: Some("timeline".into()),
            content: Some(content.clone()),
        })?;

        assert_eq!(store.list_resumes()?.len(), 1);
        assert_eq!(saved.template, "timeline");
        assert_eq!(store.resume(saved.id)?.content, content);
        assert!(store.profile()?.basics.name.is_empty());
        Ok(())
    }

    #[test]
    fn update_render_and_delete() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let resume = store.create_resume(NewResume {
            name: "Draft".into(),
            ..Default::default()
        })?;
        let custom = Template {
            name: "mine".into(),
            built_in: false,
            ..store.template(DEFAULT_TEMPLATE)?
        };
        store.save_template(&custom)?;
        let mut content = resume.content.clone();
        content.basics.name = "Alex Example".into();
        let updated = store.update_resume(
            resume.id,
            ResumeUpdate {
                template: Some(custom.name.clone()),
                content: Some(content),
                ..Default::default()
            },
        )?;
        assert_eq!(updated.name, "Draft");
        assert_eq!(updated.template, custom.name);
        let html = store.render_resume(&updated.content, &updated.template)?;
        assert!(html.contains("Alex Example"));

        assert!(
            store
                .update_resume(
                    resume.id,
                    ResumeUpdate {
                        template: Some("nope".into()),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert_eq!(store.list_resumes()?.len(), 1);
        store.delete_resume(resume.id)?;
        assert!(store.list_resumes()?.is_empty());
        Ok(())
    }

    #[test]
    #[ignore = "starts a real browser"]
    fn ats_text_reuses_pdf_export() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let resume = store.create_resume(NewResume {
            name: "ATS sample".into(),
            content: Some(crate::templates::sample_content()),
            ..Default::default()
        })?;
        let file = store.export_resume_pdf(resume.id)?;
        let bytes = std::fs::read(&file.path).expect("read exported PDF");
        let text = store.resume_ats_text(resume.id)?;
        assert!(text.text.contains(&resume.content.basics.email));
        assert!(text.reading_order_warning.is_none());
        let exports = store.resume(resume.id)?.exports;
        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].id, file.id);
        assert_eq!(std::fs::read(&file.path).expect("read exported PDF"), bytes);
        Ok(())
    }

    #[test]
    fn file_stems() {
        assert_eq!(
            file_stem("Alex - Acme/Backend: Rust"),
            "Alex - Acme-Backend- Rust"
        );
        assert_eq!(file_stem("..."), "resume");
    }
}

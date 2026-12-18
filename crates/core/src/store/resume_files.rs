use std::fmt::Write as _;
use std::path::Path;

use rusqlite::{OptionalExtension, Row, named_params};
use sha2::{Digest, Sha256};

use super::Store;
use crate::time::now;
use crate::{Error, Result, ResumeFile};

/// Where an exported PDF came from.
#[derive(Clone, Copy)]
pub(crate) struct Export<'a> {
    pub resume_id: i64,
    pub html_sha256: &'a str,
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

impl Store {
    /// Copies a resume file into the data directory and returns its id.
    pub(crate) fn store_resume_file(&mut self, path: &str, label: Option<&str>) -> Result<i64> {
        self.import_resume(path, label, false)
    }

    pub(super) fn import_resume(
        &mut self,
        path: &str,
        label: Option<&str>,
        require_pdf: bool,
    ) -> Result<i64> {
        let source = Path::new(path);
        if !source.is_absolute() {
            return Err(Error::invalid(format!(
                "resumePath must be an absolute path, got {path:?}"
            )));
        }
        let bytes = std::fs::read(source).map_err(Error::io(source))?;
        if require_pdf && !bytes.starts_with(b"%PDF-") {
            return Err(Error::invalid("staging requires a PDF resume"));
        }
        let file_name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.store_file_bytes(&bytes, &file_name, path, label, None)
    }

    /// Stores file content once per distinct content and returns its id. A label is kept from
    /// the first time one is given.
    pub(crate) fn store_file_bytes(
        &mut self,
        bytes: &[u8],
        file_name: &str,
        original_path: &str,
        label: Option<&str>,
        export: Option<Export<'_>>,
    ) -> Result<i64> {
        let sha256 = Sha256::digest(bytes)
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });

        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM resume_files WHERE sha256 = ?",
                [&sha256],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            if let Some(label) = label {
                self.conn.execute(
                    "UPDATE resume_files SET label = ?1 WHERE id = ?2 AND label IS NULL",
                    (label, id),
                )?;
            }
            return Ok(id);
        }

        let extension = Path::new(file_name)
            .extension()
            .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
            .unwrap_or_default();
        let stored_name = format!("{sha256}{extension}");
        let stored = self.data_dir.resumes().join(&stored_name);
        // Write under a temporary name and rename, so a crash never leaves a partial file
        // under the final name.
        let partial = stored.with_extension("partial");
        std::fs::write(&partial, bytes).map_err(Error::io(&partial))?;
        std::fs::rename(&partial, &stored).map_err(Error::io(&stored))?;

        self.conn.execute(
            "INSERT INTO resume_files
               (sha256, file_name, original_path, stored_name, label, size_bytes, resume_id,
                html_sha256, created_at)
             VALUES
               (:sha256, :file_name, :original_path, :stored_name, :label, :size_bytes, :resume_id,
                :html_sha256, :created_at)",
            named_params! {
                ":sha256": sha256,
                ":file_name": file_name,
                ":original_path": original_path,
                ":stored_name": stored_name,
                ":label": label,
                ":size_bytes": bytes.len() as i64,
                ":resume_id": export.map(|e| e.resume_id),
                ":html_sha256": export.map(|e| e.html_sha256),
                ":created_at": now(),
            },
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn resume_file(&self, id: i64) -> Result<ResumeFile> {
        self.conn
            .query_row("SELECT * FROM resume_files WHERE id = ?", [id], |row| {
                self.resume_file_from_row(row)
            })
            .optional()?
            .ok_or(Error::NotFound {
                what: "resume file",
                id,
            })
    }

    /// The latest PDF printed from exactly this HTML for a resume, if it is still on disk.
    pub(crate) fn export_of(
        &self,
        resume_id: i64,
        html_sha256: &str,
    ) -> Result<Option<ResumeFile>> {
        let file = self
            .conn
            .query_row(
                "SELECT * FROM resume_files WHERE resume_id = ? AND html_sha256 = ?
                 ORDER BY id DESC LIMIT 1",
                (resume_id, html_sha256),
                |row| self.resume_file_from_row(row),
            )
            .optional()?;
        Ok(file.filter(|f| Path::new(&f.path).is_file()))
    }

    /// PDFs exported from a built resume, newest first.
    pub(crate) fn resume_exports(&self, resume_id: i64) -> Result<Vec<ResumeFile>> {
        let mut statement = self
            .conn
            .prepare("SELECT * FROM resume_files WHERE resume_id = ? ORDER BY id DESC")?;
        let rows = statement.query_map([resume_id], |row| self.resume_file_from_row(row))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn resume_file_from_row(&self, row: &Row) -> rusqlite::Result<ResumeFile> {
        let stored_name: String = row.get("stored_name")?;
        Ok(ResumeFile {
            id: row.get("id")?,
            file_name: row.get("file_name")?,
            label: row.get("label")?,
            sha256: row.get("sha256")?,
            path: self
                .data_dir
                .resumes()
                .join(stored_name)
                .display()
                .to_string(),
            size_bytes: row
                .get::<_, i64>("size_bytes")?
                .try_into()
                .unwrap_or_default(),
            resume_id: row.get("resume_id")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;

    #[test]
    fn stores_each_distinct_file_once() -> Result<()> {
        let (dir, mut store) = temp_store();
        let pdf = dir.path().join("cv.pdf");
        std::fs::write(&pdf, b"%PDF resume").expect("write");
        let pdf = pdf.display().to_string();

        let first = store.store_resume_file(&pdf, None)?;
        let again = store.store_resume_file(&pdf, Some("backend EN"))?;
        assert_eq!(first, again);

        let file = store.resume_file(first)?;
        assert_eq!(file.file_name, "cv.pdf");
        assert_eq!(file.label.as_deref(), Some("backend EN"));
        assert_eq!(
            std::fs::read(&file.path).expect("stored copy"),
            b"%PDF resume"
        );

        // Editing the original doesn't touch the stored copy; the new content is a new file.
        std::fs::write(&pdf, b"%PDF edited").expect("write");
        assert_ne!(store.store_resume_file(&pdf, None)?, first);
        assert_eq!(
            std::fs::read(&file.path).expect("stored copy"),
            b"%PDF resume"
        );
        Ok(())
    }

    #[test]
    fn rejects_relative_paths() {
        let (_dir, mut store) = temp_store();
        assert!(matches!(
            store.store_resume_file("cv.pdf", None),
            Err(Error::Invalid(_))
        ));
    }
}

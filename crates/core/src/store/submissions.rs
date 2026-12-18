//! Durable local checkpoints. Nothing here interacts with an application portal.
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

use super::{
    Store,
    applications::{insert_application, validate},
    clean,
    resume_files::sha256_hex,
};
use crate::{
    DuplicateMatch, DuplicateQuery, Error, JobBoard, NewApplication, Origin, Result, ResumeFile,
    time::{date_or_today, now},
};

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListingAlias {
    pub posting_url: Option<String>,
    pub source: Option<String>,
    pub external_id: Option<String>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StageApplication {
    #[serde(flatten)]
    pub application: NewApplication,
    /// ID of an existing exported PDF (file.id, not the editable CV's id).
    pub resume_file_id: Option<i64>,
    /// Include all saved listings in this position group.
    pub position_id: Option<i64>,
    /// Other URLs or source/externalId pairs for the same vacancy.
    #[serde(default)]
    pub aliases: Vec<ListingAlias>,
    /// Only for a confirmed reapplication. Never bypasses a pending checkpoint.
    #[serde(default)]
    pub allow_duplicate: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PendingApplication {
    pub attempt_id: i64,
    pub staged_at: String,
    pub company: Option<String>,
    pub agency: Option<String>,
    pub title: String,
    pub aliases: Vec<ListingAlias>,
    pub resume_file: ResumeFile,
}

#[derive(Debug, Default, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationCheck {
    pub matches: Vec<DuplicateMatch>,
    /// Likely matches whose portal outcome is unknown. Check before submitting again.
    pub pending: Vec<PendingApplication>,
}

impl ApplicationCheck {
    pub(super) fn blocked(&self, allow_duplicate: bool) -> bool {
        !self.pending.is_empty()
            || (!allow_duplicate && self.matches.iter().any(|m| m.likely_duplicate))
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct StageOutcome {
    /// Only true when this call created the checkpoint.
    pub staged: bool,
    pub attempt: Option<PendingApplication>,
    #[serde(flatten)]
    pub check: ApplicationCheck,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Resolution {
    pub attempt_id: i64,
    pub sent: bool,
    pub application_id: Option<i64>,
}

impl NewApplication {
    pub(super) fn query(&self) -> DuplicateQuery {
        DuplicateQuery {
            company: self.company.clone(),
            agency: self.agency.clone(),
            title: Some(self.title.clone()),
            posting_url: self.posting_url.clone(),
            source: self.source.clone(),
            external_id: self.external_id.clone(),
        }
    }
}

fn verify_pdf(file: &ResumeFile) -> Result<()> {
    let path = Path::new(&file.path);
    let bytes = std::fs::read(path).map_err(Error::io(path))?;
    if !bytes.starts_with(b"%PDF-") || sha256_hex(&bytes) != file.sha256 {
        return Err(Error::invalid(
            "the stored PDF is invalid or has changed; verify its SHA-256 before continuing",
        ));
    }
    Ok(())
}

impl Store {
    fn aliases(
        &self,
        new: &NewApplication,
        position_id: Option<i64>,
        extra: Vec<ListingAlias>,
    ) -> Result<Vec<ListingAlias>> {
        let mut aliases = Vec::new();
        if new.posting_url.is_some() || (new.source.is_some() && new.external_id.is_some()) {
            aliases.push(ListingAlias {
                posting_url: new.posting_url.clone(),
                source: new.source.clone(),
                external_id: new.external_id.clone(),
            });
        }
        for item in extra {
            let item = ListingAlias {
                posting_url: clean(item.posting_url),
                source: clean(item.source),
                external_id: clean(item.external_id),
            };
            if item.posting_url.is_none() && (item.source.is_none() || item.external_id.is_none()) {
                return Err(Error::invalid(
                    "each alias needs postingUrl or source and externalId",
                ));
            }
            if !aliases.contains(&item) {
                aliases.push(item);
            }
        }
        if let Some(id) = position_id {
            let mut stmt = self.conn.prepare(
                "SELECT board, slug, external_id FROM position_listings WHERE position_id=? ORDER BY id",
            )?;
            let mut rows = stmt.query([id])?;
            let mut found = false;
            while let Some(row) = rows.next()? {
                found = true;
                let board: JobBoard = row.get(0)?;
                let item = ListingAlias {
                    posting_url: board.posting_url(&row.get::<_, String>(1)?),
                    source: Some(board.as_str().into()),
                    external_id: Some(row.get(2)?),
                };
                if !aliases.contains(&item) {
                    aliases.push(item);
                }
            }
            if !found {
                return Err(Error::NotFound {
                    what: "position",
                    id,
                });
            }
        }
        if aliases.is_empty() {
            return Err(Error::invalid(
                "give positionId, postingUrl, or source and externalId",
            ));
        }
        for alias in &aliases {
            if let Some(raw) = &alias.posting_url {
                let url =
                    url::Url::parse(raw).map_err(|_| Error::invalid("expected a posting URL"))?;
                if !matches!(url.scheme(), "http" | "https")
                    || !url.has_host()
                    || !url.username().is_empty()
                    || url.password().is_some()
                {
                    return Err(Error::invalid(
                        "posting URLs must be HTTP(S) without credentials",
                    ));
                }
            }
        }
        Ok(aliases)
    }

    pub fn pending_applications(&self) -> Result<Vec<PendingApplication>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, staged_at, draft, aliases, resume_file_id
             FROM submission_attempts WHERE state='pending' ORDER BY id DESC",
        )?;
        let mut rows = stmt.query([])?;
        let mut result = Vec::new();
        while let Some(row) = rows.next()? {
            let draft: NewApplication = serde_json::from_str(&row.get::<_, String>(2)?)?;
            result.push(PendingApplication {
                attempt_id: row.get(0)?,
                staged_at: row.get(1)?,
                company: draft.company,
                agency: draft.agency,
                title: draft.title,
                aliases: serde_json::from_str(&row.get::<_, String>(3)?)?,
                resume_file: self.resume_file(row.get(4)?)?,
            });
        }
        Ok(result)
    }

    pub fn stage_application(&mut self, input: StageApplication) -> Result<StageOutcome> {
        let mut new = validate(input.application)?;
        new.applied_on = Some(date_or_today(new.applied_on.as_deref(), "appliedOn")?);
        let aliases = self.aliases(&new, input.position_id, input.aliases)?;
        if new.posting_url.is_none() {
            new.posting_url = aliases.iter().find_map(|a| a.posting_url.clone());
        }
        if new.external_id.is_none()
            && new.source.is_none()
            && let Some(alias) = aliases
                .iter()
                .find(|a| a.external_id.is_some() && a.source.is_some())
        {
            new.source = alias.source.clone();
            new.external_id = alias.external_id.clone();
        }
        let query = new.query();
        let blocked = |check| {
            Ok(StageOutcome {
                staged: false,
                attempt: None,
                check,
            })
        };
        let check = self.check_listings(&query, &aliases)?;
        if check.blocked(input.allow_duplicate) {
            return blocked(check);
        }
        let file = match (
            input.resume_file_id,
            new.resume_id.take(),
            new.resume_path.take(),
        ) {
            (Some(id), None, None) => self.resume_file(id)?,
            (None, Some(id), None) => self.export_resume_pdf(id)?,
            (None, None, Some(path)) => {
                let id = self.import_resume(&path, new.resume_label.as_deref(), true)?;
                self.resume_file(id)?
            }
            _ => {
                return Err(Error::invalid(
                    "give exactly one of resumeFileId, resumeId or resumePath",
                ));
            }
        };
        verify_pdf(&file)?;
        // Serialize the last duplicate check and insert across MCP processes.
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let check = self.check_listings(&query, &aliases)?;
        if check.blocked(input.allow_duplicate) {
            return blocked(check);
        }
        let staged_at = now();
        tx.execute(
            "INSERT INTO submission_attempts
             (staged_at, resume_file_id, draft, aliases, state, prior_application_id)
             VALUES (?, ?, ?, ?, 'pending', (SELECT coalesce(max(id), 0) FROM applications))",
            params![
                staged_at,
                file.id,
                serde_json::to_string(&new)?,
                serde_json::to_string(&aliases)?
            ],
        )?;
        let attempt = PendingApplication {
            attempt_id: tx.last_insert_rowid(),
            staged_at,
            company: new.company,
            agency: new.agency,
            title: new.title,
            aliases,
            resume_file: file,
        };
        tx.commit()?;
        Ok(StageOutcome {
            staged: true,
            attempt: Some(attempt),
            check,
        })
    }

    pub fn resolve_application(
        &mut self,
        attempt_id: i64,
        sent: bool,
        applied_on: Option<&str>,
        existing_application_id: Option<i64>,
    ) -> Result<Resolution> {
        if (!sent && (applied_on.is_some() || existing_application_id.is_some()))
            || (existing_application_id.is_some() && applied_on.is_some())
        {
            return Err(Error::invalid(
                "only give appliedOn for a new confirmed send, or existingApplicationId to link an existing send",
            ));
        }
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let (state, draft, file_id, mut application_id, aliases, prior_id) = tx
            .query_row(
                "SELECT state, draft, resume_file_id, application_id, aliases, prior_application_id
             FROM submission_attempts WHERE id=?",
                [attempt_id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, Option<i64>>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                },
            )
            .optional()?
            .ok_or(Error::NotFound {
                what: "submission attempt",
                id: attempt_id,
            })?;
        let outcome = if sent { "sent" } else { "unsent" };
        if state == "pending" {
            if sent {
                let new: NewApplication = serde_json::from_str(
                    draft
                        .as_deref()
                        .ok_or_else(|| Error::invalid("missing staged application"))?,
                )?;
                verify_pdf(&self.resume_file(file_id)?)?;
                // Older connected clients can still write directly to the journal.
                // Exclude matches already acknowledged when staging a reapplication.
                let aliases: Vec<ListingAlias> = serde_json::from_str(&aliases)?;
                let check = self.check_listings(&new.query(), &aliases)?;
                let recent: Vec<_> = check
                    .matches
                    .iter()
                    .filter(|m| m.likely_duplicate && m.application.id > prior_id)
                    .map(|m| m.application.id)
                    .collect();
                application_id = Some(if let Some(id) = existing_application_id {
                    if !recent.contains(&id)
                        || self.application(id)?.resume_file.map(|f| f.id) != Some(file_id)
                    {
                        return Err(Error::invalid(
                            "expected a matching application recorded after staging with the same PDF",
                        ));
                    }
                    id
                } else {
                    if !recent.is_empty() {
                        return Err(Error::invalid(format!(
                            "possible matching applications recorded since staging: {recent:?}. Verify the send and PDF before linking with existingApplicationId"
                        )));
                    }
                    let date =
                        date_or_today(applied_on.or(new.applied_on.as_deref()), "appliedOn")?;
                    insert_application(&tx, &new, Some(file_id), &date, Origin::Mcp)?
                });
            }
            tx.execute(
                "UPDATE submission_attempts SET state=?1, application_id=?2, draft=NULL,
                aliases=CASE WHEN ?1='unsent' THEN '[]' ELSE aliases END WHERE id=?3",
                params![outcome, application_id, attempt_id],
            )?;
        } else if state != outcome
            || (existing_application_id.is_some() && existing_application_id != application_id)
        {
            return Err(Error::invalid(format!(
                "attempt {attempt_id} was already resolved as {state}"
            )));
        }
        tx.commit()?;
        Ok(Resolution {
            attempt_id,
            sent,
            application_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;
    use crate::{DataDir, PositionQuery, SearchQuery};

    const PDF: &[u8] = b"%PDF-1.7 staged snapshot";

    fn stage(file_id: i64) -> StageApplication {
        StageApplication {
            application: NewApplication {
                company: Some("Example".into()),
                title: "Platform Engineer".into(),
                posting_url: Some("https://example.org/jobs/42".into()),
                applied_on: Some("2026-03-29".into()),
                description: "Original posting".into(),
                ..Default::default()
            },
            aliases: vec![ListingAlias {
                source: Some("No Fluff Jobs".into()),
                external_id: Some("job42".into()),
                ..Default::default()
            }],
            resume_file_id: Some(file_id),
            ..Default::default()
        }
    }

    fn pdf(store: &mut Store) -> Result<i64> {
        store.store_file_bytes(PDF, "test.pdf", "test.pdf", None, None)
    }

    #[test]
    fn aliases_survive_restart_and_resolve_once() -> Result<()> {
        let (dir, mut store) = temp_store();
        let file = pdf(&mut store)?;
        let position = store.add_position(serde_json::from_value(serde_json::json!({
            "url":"https://other.example/role/99", "title":"Developer", "company":"Other"
        }))?)?;
        let mut input = stage(file);
        input.position_id = Some(position);
        let id = store.stage_application(input)?.attempt.unwrap().attempt_id;
        drop(store);

        let mut store = Store::open(DataDir::at(dir.path()))?;
        let query = DuplicateQuery {
            source: Some("nfj".into()),
            external_id: Some("job42".into()),
            ..Default::default()
        };
        let alias = DuplicateQuery {
            posting_url: Some("https://other.example/role/99?utm_medium=email".into()),
            ..Default::default()
        };
        for q in [&query, &alias] {
            let check = store.check_applied(q)?;
            assert!(check.matches.is_empty());
            assert_eq!(check.pending[0].attempt_id, id);
        }
        let mut retry = stage(file);
        retry.allow_duplicate = true;
        assert!(!store.stage_application(retry)?.staged);
        let direct = store.record_application(stage(file).application, true, Origin::Mcp)?;
        assert!(!direct.recorded);
        assert_eq!(direct.pending.len(), 1);
        assert!(
            store.positions(&PositionQuery::default())?.groups[0]
                .applied_id
                .is_none()
        );
        let app_id = store
            .resolve_application(id, true, None, None)?
            .application_id
            .unwrap();
        assert_eq!(
            store
                .resolve_application(id, true, None, None)?
                .application_id,
            Some(app_id)
        );
        assert!(store.resolve_application(id, false, None, None).is_err());
        assert_eq!(
            store.positions(&PositionQuery::default())?.groups[0].applied_id,
            Some(app_id)
        );
        for q in [&query, &alias] {
            let check = store.check_applied(q)?;
            assert_eq!(check.matches.len(), 1);
            assert!(check.matches[0].likely_duplicate);
            assert!(check.pending.is_empty());
        }
        let app = store.application(app_id)?;
        assert_eq!(app.description, "Original posting");
        assert_eq!(app.applied_on, "2026-03-29");
        assert_eq!(app.timeline.len(), 1);
        assert_eq!(app.resume_file.unwrap().sha256, sha256_hex(PDF));
        assert!(!store.stage_application(stage(file))?.staged);
        Ok(())
    }

    #[test]
    fn staged_pdf_is_immutable_and_failed_commit_keeps_checkpoint() -> Result<()> {
        let (dir, mut store) = temp_store();
        let path = dir.path().join("upload.pdf");
        let mut input = stage(0);
        input.resume_file_id = None;
        input.application.resume_path = Some(path.display().to_string());
        std::fs::write(&path, "invalid").unwrap();
        assert!(
            store
                .stage_application(StageApplication {
                    application: input.application.clone(),
                    ..Default::default()
                })
                .is_err()
        );
        assert_eq!(
            store
                .conn
                .query_row("SELECT count(*) FROM resume_files", [], |r| r
                    .get::<_, i64>(0))?,
            0
        );
        std::fs::write(&path, PDF).unwrap();
        let attempt = store.stage_application(input)?.attempt.unwrap();
        let id = attempt.attempt_id;
        std::fs::write(&path, b"%PDF-changed original").unwrap();
        let stored = attempt.resume_file.path;
        assert_eq!(std::fs::read(&stored).unwrap(), PDF);
        std::fs::write(&stored, b"%PDF-tampered").unwrap();
        assert!(store.resolve_application(id, true, None, None).is_err());
        std::fs::write(&stored, PDF).unwrap();
        store.conn.execute_batch(
            "CREATE TEMP TRIGGER fail BEFORE UPDATE ON submission_attempts
             BEGIN SELECT RAISE(ABORT, 'simulated crash'); END;",
        )?;
        assert!(store.resolve_application(id, true, None, None).is_err());
        assert!(store.search(&SearchQuery::default())?.is_empty());
        assert_eq!(store.pending_applications()?.len(), 1);
        store.conn.execute_batch("DROP TRIGGER fail")?;
        let app_id = store
            .resolve_application(id, true, Some("2026-03-30"), None)?
            .application_id
            .unwrap();
        assert_eq!(store.application(app_id)?.applied_on, "2026-03-30");
        Ok(())
    }

    #[test]
    fn two_clients_cannot_both_stage_and_unsent_allows_retry() -> Result<()> {
        let (dir, mut first) = temp_store();
        let mut second = Store::open(DataDir::at(dir.path()))?;
        let file = pdf(&mut first)?;
        let start = std::sync::Barrier::new(2);
        let outcomes = std::thread::scope(|scope| {
            let run = |store: &mut Store| {
                start.wait();
                store.stage_application(stage(file)).unwrap().staged
            };
            let second = &mut second;
            let other = scope.spawn(move || run(second));
            (run(&mut first), other.join().unwrap())
        });
        assert_ne!(outcomes.0, outcomes.1);
        let id = first.pending_applications()?[0].attempt_id;
        for store in [&mut first, &mut second] {
            assert!(
                store
                    .resolve_application(id, false, None, None)?
                    .application_id
                    .is_none()
            );
        }
        assert!(first.resolve_application(id, true, None, None).is_err());
        assert!(second.search(&SearchQuery::default())?.is_empty());
        assert!(second.stage_application(stage(file))?.staged);
        Ok(())
    }

    #[test]
    fn reconcile_an_existing_record_from_an_older_client() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let file = pdf(&mut store)?;
        let attempt = store
            .stage_application(stage(file))?
            .attempt
            .unwrap()
            .attempt_id;
        // Bypass the current client's duplicate guard as an older binary would.
        let tx = store.conn.transaction()?;
        let id = insert_application(
            &tx,
            &stage(file).application,
            Some(file),
            "2026-03-29",
            Origin::Mcp,
        )?;
        tx.commit()?;
        assert!(
            store
                .resolve_application(attempt, true, None, None)
                .is_err()
        );
        assert!(
            store
                .resolve_application(attempt, true, None, Some(id + 1))
                .is_err()
        );
        assert_eq!(
            store
                .resolve_application(attempt, true, None, Some(id))?
                .application_id,
            Some(id)
        );
        assert_eq!(store.search(&SearchQuery::default())?.len(), 1);
        let mut retry = stage(file);
        retry.allow_duplicate = true;
        let next = store.stage_application(retry)?.attempt.unwrap().attempt_id;
        assert_ne!(
            store
                .resolve_application(next, true, None, None)?
                .application_id,
            Some(id)
        );
        Ok(())
    }
}

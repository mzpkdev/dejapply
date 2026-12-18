use rusqlite::{OptionalExtension, Row, Transaction, named_params};

use super::{Store, clean};
use crate::normalize::{company_key, fts_query, title_key, url_key};
use crate::time::{date_or_today, now};
use crate::{
    Application, ApplicationSummary, Error, NewApplication, NewTimelineEvent, Origin,
    RecordOutcome, Result, SearchQuery, Status, TimelineEvent,
};

const SUMMARY_COLUMNS: &str = "id, company, agency, title, location, work_mode, source, \
                               applied_on, status, status_since";

impl Store {
    /// Records an application, its resume and a first "applied" timeline entry.
    ///
    /// Unless `allow_duplicate` is set, nothing is saved when an earlier application looks
    /// like the same position; the outcome then lists the matches.
    pub fn record_application(
        &mut self,
        new: NewApplication,
        allow_duplicate: bool,
        origin: Origin,
    ) -> Result<RecordOutcome> {
        let new = validate(new)?;
        let query = new.query();
        let check = self.check_listings(&query, &[])?;
        if check.blocked(allow_duplicate) {
            return Ok(RecordOutcome {
                recorded: false,
                application: None,
                matches: check.matches,
                pending: check.pending,
            });
        }
        let applied_on = date_or_today(new.applied_on.as_deref(), "appliedOn")?;
        let resume_file_id = match (new.resume_path.as_deref(), new.resume_id) {
            (Some(_), Some(_)) => {
                return Err(Error::invalid("give resumePath or resumeId, not both"));
            }
            (Some(path), None) => Some(self.store_resume_file(path, new.resume_label.as_deref())?),
            (None, Some(resume_id)) => Some(self.export_resume_pdf(resume_id)?.id),
            (None, None) => None,
        };
        let tx = Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let check = self.check_listings(&query, &[])?;
        if check.blocked(allow_duplicate) {
            return Ok(RecordOutcome {
                recorded: false,
                application: None,
                matches: check.matches,
                pending: check.pending,
            });
        }
        let id = insert_application(&tx, &new, resume_file_id, &applied_on, origin)?;
        tx.commit()?;

        Ok(RecordOutcome {
            recorded: true,
            application: Some(self.application(id)?),
            matches: check.matches,
            pending: check.pending,
        })
    }

    /// Adds a status change and/or note. The application's status becomes the status of
    /// its latest status event by date, so back-dated entries don't override newer ones.
    pub fn add_timeline_event(
        &mut self,
        application_id: i64,
        event: NewTimelineEvent,
        origin: Origin,
    ) -> Result<TimelineEvent> {
        let note = clean(event.note);
        if event.status.is_none() && note.is_none() {
            return Err(Error::invalid("give a status, a note, or both"));
        }
        let occurred_on = date_or_today(event.occurred_on.as_deref(), "occurredOn")?;

        let tx = self.conn.transaction()?;
        let exists = tx
            .query_row(
                "SELECT 1 FROM applications WHERE id = ?",
                [application_id],
                |_| Ok(()),
            )
            .optional()?;
        if exists.is_none() {
            return Err(Error::NotFound {
                what: "application",
                id: application_id,
            });
        }
        let event_id = insert_event(
            &tx,
            application_id,
            &occurred_on,
            event.status,
            note.as_deref(),
            origin,
        )?;
        if event.status.is_some() {
            tx.execute(
                "UPDATE applications SET (status, status_since) = (
                   SELECT status, occurred_on FROM timeline_events
                   WHERE application_id = :id AND status IS NOT NULL
                   ORDER BY occurred_on DESC, id DESC LIMIT 1
                 ) WHERE id = :id",
                named_params! { ":id": application_id },
            )?;
        }
        let event = tx.query_row(
            "SELECT * FROM timeline_events WHERE id = ?",
            [event_id],
            event_from_row,
        )?;
        tx.commit()?;
        Ok(event)
    }

    /// Applications matching the filters, most recently applied first.
    pub fn search(&self, query: &SearchQuery) -> Result<Vec<ApplicationSummary>> {
        let fts = query
            .text
            .as_deref()
            .map(fts_query)
            .filter(|q| !q.is_empty());
        let limit = query.limit.unwrap_or(50).clamp(1, 500);
        let mut statement = self.conn.prepare(&format!(
            "SELECT {SUMMARY_COLUMNS} FROM applications
             WHERE (:fts IS NULL OR id IN (
                     SELECT rowid FROM applications_fts WHERE applications_fts MATCH :fts))
               AND (:status IS NULL OR status = :status)
             ORDER BY applied_on DESC, id DESC
             LIMIT :limit"
        ))?;
        let rows = statement.query_map(
            named_params! { ":fts": fts, ":status": query.status, ":limit": limit },
            summary_from_row,
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn summary(&self, id: i64) -> Result<ApplicationSummary> {
        self.conn
            .query_row(
                &format!("SELECT {SUMMARY_COLUMNS} FROM applications WHERE id = ?"),
                [id],
                summary_from_row,
            )
            .optional()?
            .ok_or(Error::NotFound {
                what: "application",
                id,
            })
    }

    /// An application with its resume and full timeline.
    pub fn application(&self, id: i64) -> Result<Application> {
        let (mut application, raw) = self
            .conn
            .query_row(
                "SELECT * FROM applications WHERE id = ?",
                [id],
                application_from_row,
            )
            .optional()?
            .ok_or(Error::NotFound {
                what: "application",
                id,
            })?;
        application.salaries = serde_json::from_str(&raw.salaries)?;
        application.answers = serde_json::from_str(&raw.answers)?;
        application.resume_file = raw
            .resume_file_id
            .map(|id| self.resume_file(id))
            .transpose()?;
        application.timeline = self
            .conn
            .prepare(
                "SELECT * FROM timeline_events WHERE application_id = ?
                 ORDER BY occurred_on, id",
            )?
            .query_map([id], event_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(application)
    }
}

pub(super) fn insert_application(
    tx: &Transaction,
    new: &NewApplication,
    resume_file_id: Option<i64>,
    applied_on: &str,
    origin: Origin,
) -> Result<i64> {
    let created_at = now();

    tx.execute(
            "INSERT INTO applications (
               company, company_key, agency, agency_key, title, title_key, posting_url, url_key,
               source, external_id, location, work_mode, salaries, description, cover_letter,
               answers, resume_file_id, applied_on, status, status_since, created_at
             ) VALUES (
               :company, :company_key, :agency, :agency_key, :title, :title_key, :posting_url,
               :url_key, :source, :external_id, :location, :work_mode, :salaries, :description,
               :cover_letter, :answers, :resume_file_id, :applied_on, :status, :applied_on, :created_at
             )",
            named_params! {
                ":company": new.company,
                ":company_key": new.company.as_deref().map(company_key),
                ":agency": new.agency,
                ":agency_key": new.agency.as_deref().map(company_key),
                ":title": new.title,
                ":title_key": title_key(&new.title),
                ":posting_url": new.posting_url,
                ":url_key": new.posting_url.as_deref().map(url_key),
                ":source": new.source,
                ":external_id": new.external_id,
                ":location": new.location,
                ":work_mode": new.work_mode,
                ":salaries": serde_json::to_string(&new.salaries)?,
                ":description": new.description,
                ":cover_letter": new.cover_letter,
                ":answers": serde_json::to_string(&new.answers)?,
                ":resume_file_id": resume_file_id,
                ":applied_on": applied_on,
                ":status": Status::Applied,
                ":created_at": created_at,
            },
        )?;
    let id = tx.last_insert_rowid();
    insert_event(
        tx,
        id,
        applied_on,
        Some(Status::Applied),
        new.note.as_deref(),
        origin,
    )?;
    Ok(id)
}

pub(super) fn validate(new: NewApplication) -> Result<NewApplication> {
    let title = new.title.trim().to_owned();
    if title.is_empty() {
        return Err(Error::invalid("title is required"));
    }
    let company = clean(new.company);
    let agency = clean(new.agency);
    if company.is_none() && agency.is_none() {
        return Err(Error::invalid("give the company, the agency, or both"));
    }
    let mut salaries = new.salaries;
    for salary in &mut salaries {
        salary.currency = salary.currency.trim().to_uppercase();
        if salary.currency.is_empty() {
            return Err(Error::invalid("each salary range needs a currency"));
        }
        if let (Some(min), Some(max)) = (salary.min, salary.max)
            && min > max
        {
            return Err(Error::invalid(format!(
                "salary min {min} is above max {max}"
            )));
        }
    }
    let answers = new
        .answers
        .into_iter()
        .filter(|a| !a.question.trim().is_empty() || !a.answer.trim().is_empty())
        .collect();
    Ok(NewApplication {
        company,
        agency,
        title,
        posting_url: clean(new.posting_url),
        source: clean(new.source),
        external_id: clean(new.external_id),
        location: clean(new.location),
        work_mode: new.work_mode,
        salaries,
        description: new.description.trim().to_owned(),
        cover_letter: clean(new.cover_letter),
        answers,
        resume_path: clean(new.resume_path),
        resume_label: clean(new.resume_label),
        resume_id: new.resume_id,
        applied_on: clean(new.applied_on),
        note: clean(new.note),
    })
}

fn insert_event(
    tx: &Transaction,
    application_id: i64,
    occurred_on: &str,
    status: Option<Status>,
    note: Option<&str>,
    origin: Origin,
) -> Result<i64> {
    tx.execute(
        "INSERT INTO timeline_events (application_id, occurred_on, status, note, origin, created_at)
         VALUES (?, ?, ?, ?, ?, ?)",
        (application_id, occurred_on, status, note, origin, now()),
    )?;
    Ok(tx.last_insert_rowid())
}

fn summary_from_row(row: &Row) -> rusqlite::Result<ApplicationSummary> {
    Ok(ApplicationSummary {
        id: row.get("id")?,
        company: row.get("company")?,
        agency: row.get("agency")?,
        title: row.get("title")?,
        location: row.get("location")?,
        work_mode: row.get("work_mode")?,
        source: row.get("source")?,
        applied_on: row.get("applied_on")?,
        status: row.get("status")?,
        status_since: row.get("status_since")?,
    })
}

/// Columns of an application row that need more work than a plain read.
struct RawColumns {
    salaries: String,
    answers: String,
    resume_file_id: Option<i64>,
}

/// Reads an application row; the caller parses the JSON columns and loads the resume
/// and timeline.
fn application_from_row(row: &Row) -> rusqlite::Result<(Application, RawColumns)> {
    let application = Application {
        id: row.get("id")?,
        company: row.get("company")?,
        agency: row.get("agency")?,
        title: row.get("title")?,
        posting_url: row.get("posting_url")?,
        source: row.get("source")?,
        external_id: row.get("external_id")?,
        location: row.get("location")?,
        work_mode: row.get("work_mode")?,
        salaries: Vec::new(),
        description: row.get("description")?,
        cover_letter: row.get("cover_letter")?,
        answers: Vec::new(),
        applied_on: row.get("applied_on")?,
        status: row.get("status")?,
        status_since: row.get("status_since")?,
        created_at: row.get("created_at")?,
        resume_file: None,
        timeline: Vec::new(),
    };
    let raw = RawColumns {
        salaries: row.get("salaries")?,
        answers: row.get("answers")?,
        resume_file_id: row.get("resume_file_id")?,
    };
    Ok((application, raw))
}

fn event_from_row(row: &Row) -> rusqlite::Result<TimelineEvent> {
    Ok(TimelineEvent {
        id: row.get("id")?,
        occurred_on: row.get("occurred_on")?,
        status: row.get("status")?,
        note: row.get("note")?,
        origin: row.get("origin")?,
        created_at: row.get("created_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;
    use crate::{Answer, Contract, PayPeriod, SalaryRange, WorkMode};

    fn posting() -> NewApplication {
        NewApplication {
            company: Some("Acme Sp. z o.o.".into()),
            title: "Senior Backend Engineer".into(),
            posting_url: Some("https://justjoin.it/job-offer/acme-backend?utm_source=x".into()),
            source: Some("justjoin.it".into()),
            location: Some("Kraków".into()),
            work_mode: Some(WorkMode::Hybrid),
            salaries: vec![
                SalaryRange {
                    contract: Contract::B2b,
                    min: Some(20_000),
                    max: Some(26_000),
                    currency: "pln".into(),
                    period: PayPeriod::Month,
                },
                SalaryRange {
                    contract: Contract::Employment,
                    min: Some(17_000),
                    max: Some(22_000),
                    currency: "PLN".into(),
                    period: PayPeriod::Month,
                },
            ],
            description: "## Requirements\n- Rust\n- PostgreSQL".into(),
            cover_letter: Some("Dear Acme".into()),
            answers: vec![Answer {
                question: "Notice period?".into(),
                answer: "1 month".into(),
            }],
            applied_on: Some("2026-12-01".into()),
            note: Some("Referred by a friend".into()),
            ..Default::default()
        }
    }

    #[test]
    fn records_and_reads_back_an_application() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let outcome = store.record_application(posting(), false, Origin::Mcp)?;
        assert!(outcome.recorded);
        let app = outcome.application.expect("recorded");
        assert_eq!(app.company.as_deref(), Some("Acme Sp. z o.o."));
        assert_eq!(app.salaries[0].currency, "PLN");
        assert_eq!(app.answers.len(), 1);
        assert_eq!(app.status, Status::Applied);
        assert_eq!(app.status_since, "2026-12-01");
        assert_eq!(app.timeline.len(), 1);
        assert_eq!(
            app.timeline[0].note.as_deref(),
            Some("Referred by a friend")
        );
        Ok(())
    }

    #[test]
    fn refuses_likely_duplicates_unless_allowed() -> Result<()> {
        let (_dir, mut store) = temp_store();
        store.record_application(posting(), false, Origin::Mcp)?;

        let again = NewApplication {
            company: Some("ACME".into()),
            title: "Backend Developer".into(),
            posting_url: None,
            ..posting()
        };
        let refused = store.record_application(again.clone(), false, Origin::Mcp)?;
        assert!(!refused.recorded);
        assert!(refused.matches[0].likely_duplicate);
        assert_eq!(store.search(&SearchQuery::default())?.len(), 1);

        let allowed = store.record_application(again, true, Origin::Mcp)?;
        assert!(allowed.recorded);
        assert_eq!(store.search(&SearchQuery::default())?.len(), 2);
        Ok(())
    }

    #[test]
    fn different_role_at_same_company_is_recorded_with_a_match() -> Result<()> {
        let (_dir, mut store) = temp_store();
        store.record_application(posting(), false, Origin::Mcp)?;
        let other = NewApplication {
            title: "Frontend Developer".into(),
            posting_url: Some("https://justjoin.it/job-offer/acme-frontend".into()),
            ..posting()
        };
        let outcome = store.record_application(other, false, Origin::Mcp)?;
        assert!(outcome.recorded);
        assert_eq!(outcome.matches.len(), 1);
        assert!(!outcome.matches[0].likely_duplicate);
        Ok(())
    }

    #[test]
    fn timeline_status_follows_the_latest_dated_event() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let id = store
            .record_application(posting(), false, Origin::Mcp)?
            .application
            .expect("app")
            .id;

        let event = |status, on: &str| NewTimelineEvent {
            status: Some(status),
            note: None,
            occurred_on: Some(on.into()),
        };
        store.add_timeline_event(id, event(Status::Rejected, "2026-12-20"), Origin::Ui)?;
        // Back-dated: happened before the rejection, so the status stays rejected.
        store.add_timeline_event(id, event(Status::Interviewing, "2026-12-10"), Origin::Ui)?;
        let app = store.application(id)?;
        assert_eq!(app.status, Status::Rejected);
        assert_eq!(app.status_since, "2026-12-20");
        let order: Vec<_> = app
            .timeline
            .iter()
            .map(|e| e.occurred_on.as_str())
            .collect();
        assert_eq!(order, ["2026-12-01", "2026-12-10", "2026-12-20"]);

        assert!(
            store
                .add_timeline_event(id, NewTimelineEvent::default(), Origin::Ui)
                .is_err()
        );
        assert!(matches!(
            store.add_timeline_event(999, event(Status::Offer, "2026-12-21"), Origin::Ui),
            Err(Error::NotFound { .. })
        ));
        Ok(())
    }

    #[test]
    fn search_by_text_and_status() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let id = store
            .record_application(posting(), false, Origin::Mcp)?
            .application
            .expect("app")
            .id;
        let find = |store: &Store, text: &str, status| {
            store.search(&SearchQuery {
                text: Some(text.into()),
                status,
                limit: None,
            })
        };
        assert_eq!(find(&store, "postgre", None)?.len(), 1);
        assert_eq!(
            find(&store, "krakow", None)?.len(),
            1,
            "diacritics are ignored"
        );
        assert_eq!(find(&store, "golang", None)?.len(), 0);
        assert_eq!(find(&store, "acme", Some(Status::Rejected))?.len(), 0);
        store.add_timeline_event(
            id,
            NewTimelineEvent {
                status: Some(Status::Rejected),
                ..Default::default()
            },
            Origin::Ui,
        )?;
        assert_eq!(find(&store, "acme", Some(Status::Rejected))?.len(), 1);
        Ok(())
    }

    #[test]
    fn validation_errors() {
        let (_dir, mut store) = temp_store();
        let no_employer = NewApplication {
            company: None,
            agency: Some("  ".into()),
            ..posting()
        };
        assert!(matches!(
            store.record_application(no_employer, false, Origin::Mcp),
            Err(Error::Invalid(_))
        ));
        let bad_date = NewApplication {
            applied_on: Some("1 Dec".into()),
            ..posting()
        };
        assert!(matches!(
            store.record_application(bad_date, false, Origin::Mcp),
            Err(Error::Invalid(_))
        ));
    }
}

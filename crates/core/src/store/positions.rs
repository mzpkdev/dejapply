//! Incremental job board imports. Only local journal records count as applications.
mod similarity;

use std::collections::{HashMap, HashSet};

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, named_params, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::normalize::{company_key, fold, title_key, url_key};
use crate::{Contract, Error, PayPeriod, Result, SalaryRange, Store, WorkMode, time};

text_enum! {
    JobBoard {
        NoFluffJobs => "no_fluff_jobs",
        JustJoinIt => "just_join_it",
        TheProtocol => "the_protocol",
        SolidJobs => "solid_jobs",
        Bulldogjob => "bulldogjob",
        Pracuj => "pracuj",
        CivilService => "civil_service",
        Coi => "coi",
        Manual => "manual",
    }
}

impl JobBoard {
    pub(crate) fn from_source(source: &str) -> Option<Self> {
        match fold(source).replace(' ', "").as_str() {
            "nofluffjobs" | "nofluffjobscom" | "nfj" => Some(Self::NoFluffJobs),
            "justjoinit" | "jjit" => Some(Self::JustJoinIt),
            "theprotocol" | "theprotocolit" => Some(Self::TheProtocol),
            "solidjobs" => Some(Self::SolidJobs),
            "bulldogjob" | "bulldogjobpl" => Some(Self::Bulldogjob),
            "coi" | "coigovpl" | "centralnyosrodekinformatyki" => Some(Self::Coi),
            "civilservice" | "rekrutacjegovpl" => Some(Self::CivilService),
            "pracuj" | "pracujpl" => Some(Self::Pracuj),
            _ => None,
        }
    }

    fn posting_base(self) -> Option<&'static str> {
        Some(match self {
            Self::Coi => "https://www.coi.gov.pl/oferty-pracy/oferta/",
            Self::CivilService => "https://rekrutacje.gov.pl/kandydat/szczegoly-ogloszenia/",
            Self::Manual => return None,
            Self::NoFluffJobs => "https://nofluffjobs.com/pl/job/",
            Self::JustJoinIt => "https://justjoin.it/job-offer/",
            Self::TheProtocol => "https://theprotocol.it/szczegoly/praca/",
            Self::SolidJobs => "https://solid.jobs/offer/",
            Self::Bulldogjob => "https://bulldogjob.pl/companies/jobs/",
            Self::Pracuj => "https://www.pracuj.pl/praca/",
        })
    }

    // Only the boards with an ID in their public path can match a
    // previously saved application URL after the human-readable title changes.
    pub(super) fn path_id(self, slug: &str) -> Option<&str> {
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
        let (id, name) = match self {
            Self::CivilService => (slug, slug),
            Self::Coi => {
                // Both /oferta/123 and /oferta/title-123 identify the same vacancy.
                let id = slug.rsplit('-').next()?;
                (id, slug)
            }
            Self::SolidJobs => slug.split_once('/')?,
            Self::Bulldogjob => slug.split_once('-')?,
            Self::Pracuj | Self::TheProtocol => {
                let (name, id) = slug.split_once(",oferta,")?;
                (id, name)
            }
            _ => return None,
        };
        let valid_id = if matches!(self, Self::TheProtocol | Self::CivilService) {
            id.len() == 36
                && id.bytes().enumerate().all(|(i, c)| {
                    if matches!(i, 8 | 13 | 18 | 23) {
                        c == b'-'
                    } else {
                        c.is_ascii_hexdigit()
                    }
                })
        } else {
            digits(id)
        };
        // Pracuj encodes plus signs in titles such as C++.
        let name_ok = valid_name(name)
            || (self == Self::Pracuj && valid_name(&name.replace("%2b", "-").replace("%2B", "-")));
        (valid_id && name_ok).then_some(id)
    }

    pub fn posting_url(self, slug: &str) -> Option<String> {
        match self {
            Self::Manual => return manual_url(slug).map(String::from),
            Self::NoFluffJobs | Self::JustJoinIt if !valid_name(slug) => return None,
            Self::NoFluffJobs | Self::JustJoinIt => (),
            _ => {
                self.path_id(slug)?;
            }
        }
        Some(format!("{}{slug}", self.posting_base()?))
    }
}

// A manual slug is the complete link. Validate again when opening it via IPC.
fn manual_url(raw: &str) -> Option<url::Url> {
    let raw = raw.trim();
    if raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let url = url::Url::parse(raw).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

// Arbitrary career sites can identify postings by query parameter or hash route.
// Keep those identifiers while ignoring common tracking tags.
fn manual_key(mut url: url::Url) -> String {
    let mut params: Vec<_> = url
        .query_pairs()
        .filter(|(k, _)| {
            let key = k.to_ascii_lowercase();
            !key.starts_with("utm_")
                && !matches!(key.as_str(), "refid" | "trackingid" | "gclid" | "fbclid")
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    params.sort();
    url.set_query(None);
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params);
    }
    if matches!(url.fragment(), Some("" | "apply")) {
        url.set_fragment(None);
    }
    let host = url.host_str().unwrap_or_default();
    let host = host.strip_prefix("www.").unwrap_or(host);
    format!(
        "{host}{}{}{}",
        &url[url::Position::AfterHost..url::Position::BeforePath],
        url.path().trim_end_matches('/'),
        &url[url::Position::AfterPath..]
    )
}

#[derive(Debug, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct ManualPosition {
    #[schemars(description = "Direct HTTP or HTTPS link to the job posting.")]
    pub url: String,
    pub title: String,
    pub company: String,
    #[serde(default)]
    pub cities: Vec<String>,
    pub work_mode: Option<WorkMode>,
    #[serde(default)]
    pub seniority: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
}

fn trimmed(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .filter_map(|value| super::clean(Some(value)))
        .collect()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Position {
    pub board: JobBoard,
    pub external_id: String,
    pub slug: String,
    pub title: String,
    pub company: String,
    pub cities: Vec<String>,
    pub work_mode: Option<WorkMode>,
    pub seniority: Vec<String>,
    pub skills: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<String>,
    // Published pay when the source omits the period, excluded from rate comparisons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub salary_text: Option<String>,
    pub salary: Option<SalaryRange>,
    pub expires_at: Option<String>,
}

#[derive(Debug)]
pub struct PositionPage {
    pub listings: Vec<Position>,
    pub has_more: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PositionGroup {
    pub id: i64,
    pub first_seen: String,
    pub last_seen: String,
    pub salary_changed_at: Option<String>,
    pub dismissed: bool,
    pub expired: bool,
    pub listings: Vec<Position>,
    pub applied_id: Option<i64>,
    pub similar_id: Option<i64>,
    pub duplicate_of: Option<Position>,
}

// Preserve seniority and punctuation (C, C# and C++ are different jobs). Never
// collapse two distinct IDs from one board just because their descriptions match.
#[derive(Serialize)]
struct GroupKey {
    employer: String,
    title: String,
    cities: Vec<String>,
    levels: Vec<String>,
    mode: &'static str,
}

fn group_key(p: &Position) -> Option<GroupKey> {
    let employer = company_key(&p.company);
    let mode = p.work_mode?;
    let mut cities: Vec<_> = p.cities.iter().map(|city| fold(city)).collect();
    if mode == WorkMode::Remote {
        cities.clear();
    } else if cities.is_empty() {
        return None;
    }
    if employer.is_empty() {
        return None;
    }
    cities.sort();
    let mut levels: Vec<_> = p.seniority.iter().map(|s| fold(s)).collect();
    levels.sort();
    let title = p
        .title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    Some(GroupKey {
        employer,
        title,
        cities,
        levels,
        mode: mode.as_str(),
    })
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BoardSync {
    pub board: JobBoard,
    pub last_success: String,
    pub page: u32,
    pub has_more: bool,
}

#[derive(Debug, Default, Deserialize, JsonSchema, TS)]
#[serde(default, rename_all = "camelCase")]
#[ts(export)]
pub struct PositionQuery {
    #[schemars(
        description = "Partial title, company, location, skill, level or saved board search term."
    )]
    pub keyword: String,
    pub work_mode: Option<WorkMode>,
    #[schemars(description = "Partial city name, with or without Polish accents.")]
    pub city: String,
    #[schemars(description = "Partial employer name.")]
    pub company: String,
    #[schemars(description = "Exact skill tag, case-insensitive, e.g. Java or C++.")]
    pub skill: String,
    #[schemars(
        description = "Exact level, e.g. trainee, junior, mid, senior, expert, lead, manager or c_level."
    )]
    pub seniority: String,
    pub contract: Option<Contract>,
    #[schemars(description = "Require disclosed pay in any currency.")]
    pub salary_only: bool,
    #[schemars(
        description = "Require the PLN range to reach this amount in payPeriod. Open-ended ranges use the starting amount."
    )]
    pub minimum_pln: Option<u32>,
    #[schemars(description = "Period for minimumPln. Defaults to month.")]
    pub pay_period: Option<PayPeriod>,
    pub board: Option<JobBoard>,
    #[schemars(
        description = "Defaults to available. New covers the last 24 hours. Not applied excludes confirmed applications."
    )]
    pub view: PositionView,
    #[serde(default = "default_position_limit")]
    #[schemars(range(min = 1, max = 50))]
    pub limit: u32,
}

fn default_position_limit() -> u32 {
    10
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PositionCursor {
    pub first_seen: String,
    pub id: i64,
}

#[derive(Debug, Default, Deserialize, Serialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PositionView {
    #[default]
    Available,
    New,
    NotApplied,
    SalaryChanged,
    Dismissed,
    Expired,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PositionResults {
    pub groups: Vec<PositionGroup>,
    pub total: u32,
    pub syncs: Vec<BoardSync>,
}

fn new_position(tx: &Transaction<'_>, dismissed: bool) -> Result<i64> {
    tx.execute("INSERT INTO positions (dismissed) VALUES (?)", [dismissed])?;
    Ok(tx.last_insert_rowid())
}

// Revisit only fingerprints affected by this import. A new same-board opening
// makes a previous pair ambiguous, so split it and preserve the dismissal.
fn reconcile(tx: &Transaction<'_>, key: &str) -> Result<()> {
    let mut statement = tx.prepare_cached(
        "SELECT l.id, l.board, p.id, p.dismissed FROM position_listings l
         JOIN positions p ON p.id=l.position_id WHERE l.match_key=? ORDER BY p.id, l.id",
    )?;
    let rows = statement
        .query_map([key], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, bool>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(&(_, _, first, _)) = rows.first() else {
        return Ok(());
    };
    let mut boards = HashSet::new();
    if rows.iter().all(|(_, board, _, _)| boards.insert(board)) {
        if rows.iter().any(|r| r.2 != first) {
            let dismissed = rows.iter().any(|r| r.3);
            tx.execute(
                "UPDATE positions SET dismissed=? WHERE id=?",
                params![dismissed, first],
            )?;
            tx.execute(
                "UPDATE position_listings SET position_id=? WHERE match_key=?",
                params![first, key],
            )?;
            for (_, _, id, _) in rows {
                if id != first {
                    tx.execute("DELETE FROM positions WHERE id=?", [id])?;
                }
            }
        }
    } else {
        let mut seen = HashSet::new();
        for (listing, _, id, dismissed) in rows {
            if !seen.insert(id) {
                let fresh = new_position(tx, dismissed)?;
                tx.execute(
                    "UPDATE position_listings SET position_id=? WHERE id=?",
                    [fresh, listing],
                )?;
            }
        }
    }
    Ok(())
}

impl Store {
    /// Avoid repeating a successful background request when the page is reopened.
    pub fn board_due(&self, board: JobBoard) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM position_syncs WHERE board=? AND keyword='' AND remote=0
             AND unixepoch(last_success) > unixepoch('now') - 180)",
            [board], |row| row.get(0),
        )?)
    }

    pub fn add_position(&mut self, input: ManualPosition) -> Result<i64> {
        let url = manual_url(&input.url).ok_or_else(|| {
            Error::invalid("Enter an HTTP or HTTPS posting URL without credentials.")
        })?;
        let title =
            super::clean(Some(input.title)).ok_or_else(|| Error::invalid("Enter a job title."))?;
        let company =
            super::clean(Some(input.company)).ok_or_else(|| Error::invalid("Enter a company."))?;
        let board = JobBoard::Manual;
        let item = Position {
            board,
            slug: url.to_string(),
            external_id: manual_key(url),
            title,
            company,
            cities: trimmed(input.cities),
            work_mode: input.work_mode,
            seniority: trimmed(input.seniority),
            skills: trimmed(input.skills),
            category: None,
            salary_text: None,
            salary: None,
            expires_at: None,
        };
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some((source, slug)) = posting_identity(&url_key(&item.slug)) {
            let slug = slug.replace("%2C", ",").replace("%2c", ",");
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM position_listings
                 WHERE board=? AND (slug=? OR external_id=?))",
                params![source, slug, source.path_id(&slug)],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(Error::invalid(
                    "This posting is already saved from a job board.",
                ));
            }
        }
        let key = item.external_id.clone();
        Self::store_listings(&tx, board, "", vec![item], &time::now())?;
        let id = tx.query_row(
            "SELECT position_id FROM position_listings WHERE board=? AND external_id=?",
            params![board, key],
            |r| r.get(0),
        )?;
        tx.commit()?;
        Ok(id)
    }

    pub fn save_positions(
        &mut self,
        board: JobBoard,
        keyword: &str,
        remote: bool,
        page: u32,
        result: PositionPage,
    ) -> Result<()> {
        self.import_positions(board, keyword, remote, page, result, &time::now())
    }

    fn import_positions(
        &mut self,
        board: JobBoard,
        keyword: &str,
        remote: bool,
        page: u32,
        result: PositionPage,
        now: &str,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let keyword = keyword.trim().to_lowercase();
        if board == JobBoard::Manual {
            return Err(Error::invalid("Manual positions cannot be refreshed."));
        }
        Self::store_listings(&tx, board, &keyword, result.listings, now)?;
        // A refresh of page one shouldn't reset the backfill cursor.
        tx.execute(
            "INSERT INTO position_syncs(board, keyword, remote, last_success, page, has_more)
             VALUES (?1,?2,?3,?4,?5,?6)
             ON CONFLICT(board,keyword,remote) DO UPDATE SET last_success=excluded.last_success,
             page=max(page,excluded.page), has_more=CASE WHEN excluded.page>=page THEN excluded.has_more ELSE has_more END",
            params![board,keyword,remote,now,page,result.has_more],
        )?;
        tx.commit()?;
        Ok(())
    }

    fn store_listings(
        tx: &Transaction<'_>,
        board: JobBoard,
        keyword: &str,
        listings: Vec<Position>,
        now: &str,
    ) -> Result<()> {
        let mut affected = HashSet::new();
        let mut seen_ids = HashSet::new();
        let mut seen_slugs = HashSet::new();
        for item in listings {
            if item.board != board
                || item.external_id.is_empty()
                || board.posting_url(&item.slug).is_none()
            {
                return Err(Error::invalid("Invalid job listing"));
            }
            if !seen_ids.insert(item.external_id.clone()) || !seen_slugs.insert(item.slug.clone()) {
                continue;
            }
            let key = group_key(&item)
                .map(|key| serde_json::to_string(&key))
                .transpose()?;
            let mut lookup = tx.prepare_cached(
                "SELECT id, position_id, match_key, payload FROM position_listings
                 WHERE board=?1 AND (external_id=?2 OR slug=?3)
                 ORDER BY external_id=?2 DESC LIMIT 1",
            )?;
            let old = lookup
                .query_row(params![board, item.external_id, item.slug], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                })
                .optional()?;
            let (id, position, changed) = if let Some((id, mut position, old_key, payload)) = old {
                if board == JobBoard::Manual {
                    return Err(Error::invalid(
                        "This posting is already saved. Check Dismissed if it’s hidden.",
                    ));
                }
                if old_key != key {
                    affected.extend(old_key);
                    affected.extend(key.clone());
                    // Detach a revised listing before reconciling its old and new peers.
                    if let Some(dismissed) = tx
                        .query_row(
                            "SELECT dismissed FROM positions WHERE id=?1 AND EXISTS
                         (SELECT 1 FROM position_listings WHERE position_id=?1 AND id<>?2)",
                            params![position, id],
                            |r| r.get::<_, bool>(0),
                        )
                        .optional()?
                    {
                        position = new_position(tx, dismissed)?;
                    }
                }
                let previous: Position = serde_json::from_str(&payload)?;
                (
                    Some(id),
                    position,
                    previous.salary != item.salary || previous.salary_text != item.salary_text,
                )
            } else {
                affected.extend(key.clone());
                (None, new_position(tx, false)?, false)
            };
            let text = format!(
                "{} {} {} {} {} {}",
                item.title,
                item.category.as_deref().unwrap_or_default(),
                item.company,
                item.cities.join(" "),
                item.skills.join(" "),
                item.seniority.join(" ")
            )
            .to_lowercase();
            let mut upsert = tx.prepare_cached(
                "INSERT INTO position_listings
                 (id, position_id, board, external_id, slug, match_key, company_key, title_key,
                  search_text, remote, payload, first_seen, last_seen, salary_changed_at, expires_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?12,?13,?14)
                 ON CONFLICT(id) DO UPDATE SET position_id=excluded.position_id,
                 external_id=excluded.external_id, slug=excluded.slug, match_key=excluded.match_key,
                 company_key=excluded.company_key, title_key=excluded.title_key, search_text=excluded.search_text,
                 remote=excluded.remote, payload=excluded.payload, last_seen=excluded.last_seen,
                 expires_at=excluded.expires_at, salary_changed_at=coalesce(excluded.salary_changed_at, salary_changed_at)
                 RETURNING id",
            )?;
            let listing_id: i64 = upsert.query_row(
                params![
                    id,
                    position,
                    board,
                    item.external_id,
                    item.slug,
                    key,
                    company_key(&item.company),
                    title_key(&item.title),
                    text,
                    item.work_mode == Some(WorkMode::Remote),
                    serde_json::to_string(&item)?,
                    now,
                    changed.then_some(now),
                    item.expires_at,
                ],
                |row| row.get(0),
            )?;
            if !keyword.is_empty() {
                tx.execute(
                    "INSERT OR IGNORE INTO listing_keywords(keyword,listing_id) VALUES (?,?)",
                    params![keyword, listing_id],
                )?;
            }
        }
        for key in affected {
            reconcile(tx, &key)?;
        }
        Ok(())
    }

    pub fn dismiss_position(&self, id: i64, dismissed: bool) -> Result<()> {
        if self.conn.execute(
            "UPDATE positions SET dismissed=? WHERE id=?",
            params![dismissed, id],
        )? == 0
        {
            return Err(Error::NotFound {
                what: "position",
                id,
            });
        }
        Ok(())
    }
}

pub(super) fn posting_identity(url_key: &str) -> Option<(JobBoard, &str)> {
    // Journal URL keys already omit schemes, www., trailing slashes and tracking parameters.
    if let Some(slug) = url_key.strip_prefix("nofluffjobs.com/job/") {
        return Some((JobBoard::NoFluffJobs, slug));
    }
    if let Some(path) = url_key.strip_prefix("kariera.coi.gov.pl/pl/")
        && let Some((_, id)) = path.rsplit_once(",ja,")
        && !id.is_empty()
        && id.bytes().all(|c| c.is_ascii_digit())
    {
        return Some((JobBoard::Coi, id));
    }
    JobBoard::ALL.iter().find_map(|&board| {
        let base = board
            .posting_base()?
            .trim_start_matches("https://")
            .trim_start_matches("www.");
        url_key.strip_prefix(base).map(|slug| (board, slug))
    })
}

impl Store {
    /// Compare compact metadata against the journal, decoding full listings only for visible rows.
    pub fn positions(&self, query: &PositionQuery) -> Result<PositionResults> {
        self.positions_after(query, None)
    }

    /// Continue after the last group in first-seen order, even if newer jobs arrived.
    pub fn positions_after(
        &self,
        query: &PositionQuery,
        cursor: Option<&PositionCursor>,
    ) -> Result<PositionResults> {
        if let Some(cursor) = cursor
            && (cursor.id <= 0
                || cursor.first_seen.len() != 20
                || !cursor.first_seen.ends_with('Z')
                || cursor.first_seen.parse::<jiff::Timestamp>().is_err())
        {
            return Err(Error::invalid(
                "Invalid cursor. Pass nextCursor from the previous search.",
            ));
        }
        let tx = self.conn.unchecked_transaction()?;
        let keyword = query.keyword.trim().to_lowercase();
        let mut sync_statement = tx.prepare(
            "SELECT board,last_success,page,has_more FROM position_syncs WHERE keyword=? AND remote=?",
        )?;
        let syncs = sync_statement
            .query_map(
                params![keyword, query.work_mode == Some(WorkMode::Remote)],
                |row| {
                    Ok(BoardSync {
                        board: row.get(0)?,
                        last_success: row.get(1)?,
                        page: row.get(2)?,
                        has_more: row.get(3)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        // Find existing applications via the boards' unique indexes. Searching
        // a large collection never needs to parse a URL for every saved job.
        let mut applied = HashMap::<i64, i64>::new();
        let mut roles = HashMap::new();
        let mut by_url =
            tx.prepare("SELECT position_id FROM position_listings WHERE board=? AND slug=?")?;
        let mut by_id = tx
            .prepare("SELECT position_id FROM position_listings WHERE board=? AND external_id=?")?;
        let mut statement = tx.prepare(
            "SELECT a.id, a.url_key, a.source, a.external_id, a.company_key, a.agency_key,
                    a.title_key, a.posting_url, s.aliases
             FROM applications a LEFT JOIN submission_attempts s ON s.application_id=a.id
             ORDER BY a.applied_on, a.id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let mut mark = |raw: Option<&str>,
                            key: Option<&str>,
                            source: Option<&str>,
                            external: Option<&str>|
             -> Result<()> {
                if let Some(url) = raw.and_then(manual_url)
                    && let Some(position) = by_id
                        .query_row(params![JobBoard::Manual, manual_key(url)], |r| r.get(0))
                        .optional()?
                {
                    applied.insert(position, id);
                }
                if let Some((board, slug)) = key.and_then(posting_identity) {
                    let slug = slug.replace("%2C", ",").replace("%2c", ",");
                    let position = if let Some(id) = board.path_id(&slug) {
                        by_id
                            .query_row(params![board, id], |r| r.get(0))
                            .optional()?
                    } else {
                        by_url
                            .query_row(params![board, slug], |r| r.get(0))
                            .optional()?
                    };
                    if let Some(position) = position {
                        applied.insert(position, id);
                    }
                }
                if let Some(board) = source.and_then(JobBoard::from_source)
                    && let Some(external) = external
                    && let Some(position) = by_id
                        .query_row(params![board, external], |r| r.get(0))
                        .optional()?
                {
                    applied.insert(position, id);
                }
                Ok(())
            };
            mark(
                row.get::<_, Option<String>>(7)?.as_deref(),
                row.get::<_, Option<String>>(1)?.as_deref(),
                row.get::<_, Option<String>>(2)?.as_deref(),
                row.get::<_, Option<String>>(3)?.as_deref(),
            )?;
            if let Some(aliases) = row.get::<_, Option<String>>(8)? {
                for alias in serde_json::from_str::<Vec<crate::ListingAlias>>(&aliases)? {
                    let raw = alias.posting_url.as_deref();
                    mark(
                        raw,
                        raw.map(url_key).as_deref(),
                        alias.source.as_deref(),
                        alias.external_id.as_deref(),
                    )?;
                }
            }
            for column in [4, 5] {
                if let Some(company) = row.get::<_, Option<String>>(column)? {
                    roles.insert((company, row.get::<_, String>(6)?), id);
                }
            }
        }

        let excluded = if matches!(query.view, PositionView::NotApplied) {
            serde_json::to_string(&applied.keys().collect::<Vec<_>>())?
        } else {
            "[]".into()
        };
        let now = time::now();
        let mut stmt = tx.prepare(include_str!("positions.sql"))?;
        let dismissed = matches!(query.view, PositionView::Dismissed);
        let expired = matches!(query.view, PositionView::Expired);
        let city = fold(query.city.trim());
        let skill = query.skill.trim();
        let mut rows = stmt.query(named_params! {
            ":now": now,
            ":board": query.board,
            ":mode": query.work_mode,
            ":city": city,
            ":company": fold(query.company.trim()),
            ":skill": skill,
            ":level": query.seniority.trim(),
            ":contract": query.contract,
            ":paid": query.salary_only,
            ":minimum": query.minimum_pln,
            ":period": query.pay_period.unwrap_or(PayPeriod::Month),
            ":keyword": keyword,
            ":include_expired": expired || dismissed,
            ":dismissed": dismissed,
            ":expired": expired,
            ":recent": matches!(query.view, PositionView::New),
            ":salary_changed": matches!(query.view, PositionView::SalaryChanged),
            ":excluded": excluded,
            ":after_time": cursor.map(|c| &c.first_seen),
            ":after_id": cursor.map(|c| c.id),
            ":rows": query.limit.max(1),
        })?;
        let mut total = 0;
        let mut groups = Vec::<PositionGroup>::new();
        while let Some(row) = rows.next()? {
            total = row.get(6)?;
            // The count survives an empty page, e.g. if the remaining jobs expired.
            let Some(id) = row.get::<_, Option<i64>>(0)? else {
                break;
            };
            if groups.last().is_none_or(|g| g.id != id) {
                groups.push(PositionGroup {
                    id,
                    first_seen: row.get(1)?,
                    last_seen: row.get(2)?,
                    salary_changed_at: row.get(3)?,
                    dismissed: row.get(4)?,
                    expired: row.get(5)?,
                    listings: vec![],
                    applied_id: applied.get(&id).copied(),
                    similar_id: None,
                    duplicate_of: None,
                });
            }
            let group = groups.last_mut().unwrap();
            let role = (row.get::<_, String>(7)?, row.get::<_, String>(8)?);
            group.similar_id = group.similar_id.or_else(|| roles.get(&role).copied());
            let mut listing: Position = serde_json::from_str(&row.get::<_, String>(9)?)?;
            // The compact row only shows the first city and three skills.
            if group.listings.is_empty() {
                if !city.is_empty() {
                    listing
                        .cities
                        .sort_by_key(|name| !fold(name).contains(&city));
                }
                if !skill.is_empty() {
                    listing
                        .skills
                        .sort_by_key(|name| !name.eq_ignore_ascii_case(skill));
                }
            }
            group.listings.push(listing);
        }
        similarity::suggest(&tx, &mut groups, &now)?;
        Ok(PositionResults {
            groups,
            total,
            syncs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NewApplication, Origin, store::tests::temp_store};

    fn listing(board: JobBoard, id: &str) -> Position {
        Position {
            board,
            external_id: id.into(),
            slug: format!("acme-technical-{id}"),
            title: "C++ Developer".into(),
            company: "Acme".into(),
            cities: vec!["Gdańsk".into()],
            work_mode: Some(WorkMode::Hybrid),
            seniority: vec!["Senior".into()],
            skills: vec![],
            category: None,
            salary_text: None,
            salary: None,
            expires_at: None,
        }
    }

    fn manual(url: &str) -> ManualPosition {
        ManualPosition {
            url: url.into(),
            company: "  Acme  ".into(),
            title: " Developer ".into(),
            work_mode: Some(WorkMode::Remote),
            cities: vec![" Łódź ".into()],
            skills: vec![" Rust ".into(), " ".into()],
            seniority: vec![],
        }
    }

    #[test]
    fn manual_entries_survive_restart_and_match_only_their_own_posting() -> Result<()> {
        let (dir, mut store) = temp_store();
        let link = "https://careers.example.org/jobs?opening=42&utm_source=site";
        let id = store.add_position(manual(link))?;
        let clean = "https://careers.example.org/jobs?opening=42";
        assert!(store.add_position(manual(clean)).is_err());
        let other = store.add_position(manual("https://careers.example.org/jobs?opening=43"))?;
        drop(store);
        let mut store = Store::open(crate::DataDir::at(dir.path()))?;
        let filter = PositionQuery {
            board: Some(JobBoard::Manual),
            skill: "rust".into(),
            city: "lodz".into(),
            work_mode: Some(WorkMode::Remote),
            ..query(PositionView::Available)
        };
        let saved = store.positions(&filter)?;
        assert_eq!(saved.total, 2);
        assert!(saved.syncs.is_empty());
        assert!(saved.groups.iter().all(|g| g.applied_id.is_none()));
        let listing = &saved.groups.iter().find(|g| g.id == id).unwrap().listings[0];
        assert_eq!(listing.company, "Acme");
        assert_eq!(listing.title, "Developer");
        assert_eq!(listing.skills, ["Rust"]);
        assert_eq!(listing.board.posting_url(&listing.slug).unwrap(), link);
        let application = store
            .record_application(
                NewApplication {
                    company: Some("Acme".into()),
                    title: "Developer".into(),
                    posting_url: Some(clean.into()),
                    ..Default::default()
                },
                false,
                Origin::Mcp,
            )?
            .application
            .unwrap();
        assert_eq!(
            store
                .positions(&filter)?
                .groups
                .iter()
                .find(|g| g.id == id)
                .unwrap()
                .applied_id,
            Some(application.id)
        );
        let remaining = store.positions(&query(PositionView::NotApplied))?;
        assert_eq!(remaining.total, 1);
        assert_eq!(remaining.groups[0].id, other);
        store.dismiss_position(id, true)?;
        assert!(store.add_position(manual(link)).is_err());
        assert_eq!(
            store.positions(&query(PositionView::Dismissed))?.groups[0].id,
            id
        );
        Ok(())
    }

    #[test]
    fn manual_entries_validate_before_saving_and_opening() -> Result<()> {
        let (_dir, mut store) = temp_store();
        for url in [
            "",
            "file:///etc/hosts",
            "javascript:alert(1)",
            "https://",
            "https://name:password@jobs.test",
            "https://example.com/a b",
        ] {
            assert!(JobBoard::Manual.posting_url(url).is_none());
            assert!(store.add_position(manual(url)).is_err());
        }
        let job = || manual("https://example.com/jobs");
        assert!(
            store
                .add_position(ManualPosition {
                    company: " ".into(),
                    ..job()
                })
                .is_err()
        );
        assert!(
            store
                .add_position(ManualPosition {
                    title: " ".into(),
                    ..job()
                })
                .is_err()
        );
        assert_eq!(store.positions(&query(PositionView::Available))?.total, 0);
        let board = JobBoard::JustJoinIt;
        store.save_positions(board, "", false, 1, page(vec![listing(board, "1")]))?;
        assert!(
            store
                .add_position(manual(
                    "https://justjoin.it/job-offer/acme-technical-1?utm_source=mail"
                ))
                .is_err()
        );
        assert_eq!(store.positions(&query(PositionView::Available))?.total, 1);
        Ok(())
    }

    #[test]
    fn public_links_round_trip_and_match_application_history_across_boards() -> Result<()> {
        let (_dir, mut store) = temp_store();
        assert!(
            JobBoard::Pracuj
                .posting_url("c%2b%2B-dev,oferta,123")
                .is_some()
        );
        assert!(
            JobBoard::Pracuj
                .posting_url("bad%2fpath,oferta,123")
                .is_none()
        );
        let uuid = "01000000-7263-6b8a-62c5-08df5c58fac4";
        assert_eq!(
            JobBoard::Coi.path_id("dev-warszawa---hybrydowa-123"),
            Some("123")
        );
        assert_eq!(
            posting_identity("kariera.coi.gov.pl/pl/dev,ja,123"),
            Some((JobBoard::Coi, "123"))
        );
        for (board, name, id, slug) in [
            (JobBoard::Coi, "coi.gov.pl", "123", "123".into()),
            (
                JobBoard::CivilService,
                "rekrutacje.gov.pl",
                uuid,
                uuid.into(),
            ),
            (
                JobBoard::TheProtocol,
                "theprotocol.it",
                uuid,
                format!("java-dev,oferta,{uuid}"),
            ),
            (
                JobBoard::SolidJobs,
                "SOLID.Jobs",
                "123",
                "123/java-dev".into(),
            ),
            (
                JobBoard::Bulldogjob,
                "Bulldogjob.pl",
                "123",
                "123-java-dev".into(),
            ),
            (
                JobBoard::Pracuj,
                "Pracuj.pl",
                "123",
                "java-dev,oferta,123".into(),
            ),
        ] {
            let url = board.posting_url(&slug).unwrap();
            assert_eq!(JobBoard::from_source(name), Some(board));
            let key = crate::normalize::url_key(&url);
            assert_eq!(posting_identity(&key), Some((board, slug.as_str())));
            assert_eq!(board.path_id(&slug), Some(id));
            for bad in [
                "../other",
                "//evil.test",
                "123/../dev",
                "123-dev?x",
                "dev,oferta,1#x",
                "123/dev/more",
            ] {
                assert!(board.posting_url(bad).is_none());
            }
            let item = Position {
                slug,
                ..listing(board, id)
            };
            for _ in 0..2 {
                store.save_positions(board, "", false, 1, page(vec![item.clone()]))?;
            }
        }
        let q = query(PositionView::Available);
        let before = store.positions(&q)?;
        assert_eq!(before.total, 1);
        assert_eq!(before.groups[0].listings.len(), 6);
        let application = store
            .record_application(
                NewApplication {
                    company: Some("Acme".into()),
                    title: "Java".into(),
                    posting_url: Some(
                        "https://www.pracuj.pl/praca/old-title%2Coferta%2C123?ref=mail".into(),
                    ),
                    ..Default::default()
                },
                false,
                Origin::Mcp,
            )?
            .application
            .unwrap();
        assert_eq!(
            store.positions(&q)?.groups[0].applied_id,
            Some(application.id)
        );
        Ok(())
    }

    #[test]
    fn distinguish_exact_postings_from_similar_history() -> Result<()> {
        for (board, id, applied) in [
            (JobBoard::NoFluffJobs, "1", true),
            (JobBoard::NoFluffJobs, "abc", true),
            (JobBoard::JustJoinIt, "abc", false),
        ] {
            let (_dir, mut store) = temp_store();
            let saved = store
                .record_application(
                    NewApplication {
                        company: Some("Acme".into()),
                        title: "C++ Developer".into(),
                        posting_url: Some(
                            "https://nofluffjobs.com/job/acme-technical-1?ref=mail".into(),
                        ),
                        source: Some("No Fluff Jobs".into()),
                        external_id: Some("abc".into()),
                        ..Default::default()
                    },
                    false,
                    Origin::Mcp,
                )?
                .application
                .unwrap();
            let q = PositionQuery {
                limit: 50,
                board: Some(board),
                ..Default::default()
            };
            let item = listing(board, id);
            store.save_positions(board, "", false, 1, page(vec![item]))?;
            let result = store.positions(&q)?;
            let groups = result.groups;
            assert_eq!(groups.len(), 1);
            assert_eq!(groups[0].applied_id, applied.then_some(saved.id));
            let excluded = store.positions(&PositionQuery {
                view: PositionView::NotApplied,
                ..q
            })?;
            assert_eq!(excluded.total, u32::from(!applied));
            if !applied {
                assert_eq!(groups[0].similar_id, Some(saved.id));
            }
        }
        Ok(())
    }

    fn page(listings: Vec<Position>) -> PositionPage {
        PositionPage {
            listings,
            has_more: true,
        }
    }

    fn query(view: PositionView) -> PositionQuery {
        PositionQuery {
            limit: 50,
            view,
            ..Default::default()
        }
    }

    #[test]
    fn cursor_breaks_first_seen_ties_and_skips_newer_imports() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let board = JobBoard::NoFluffJobs;
        let batch = |ids: &[&str]| page(ids.iter().map(|id| listing(board, id)).collect());
        store.import_positions(board, "", false, 1, batch(&["one"]), "2026-01-01T00:00:00Z")?;
        store.import_positions(
            board,
            "",
            false,
            1,
            batch(&["two", "three"]),
            "2026-01-02T00:00:00Z",
        )?;
        let q = PositionQuery {
            limit: 1,
            ..Default::default()
        };
        let first = store.positions(&q)?;
        assert_eq!(first.total, 3);
        let cursor = |g: &PositionGroup| PositionCursor {
            id: g.id,
            first_seen: g.first_seen.clone(),
        };
        let first = &first.groups[0];
        store.import_positions(
            board,
            "",
            false,
            1,
            batch(&["four"]),
            "2026-01-03T00:00:00Z",
        )?;
        let second = store.positions_after(&q, Some(&cursor(first)))?;
        assert_eq!(second.total, 4);
        let second = &second.groups[0];
        assert_eq!(second.first_seen, first.first_seen);
        assert!(second.id > first.id);
        let last = store.positions_after(&q, Some(&cursor(second)))?;
        assert_eq!(last.groups[0].listings[0].external_id, "one");
        let empty = store.positions_after(&q, Some(&cursor(&last.groups[0])))?;
        assert!(empty.groups.is_empty());
        assert_eq!(empty.total, 4);
        Ok(())
    }

    #[test]
    fn filters_match_one_listing_and_keep_its_other_links() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let mut a = listing(JobBoard::NoFluffJobs, "a");
        a.cities.push("Łódź".into());
        a.skills.push("JavaScript".into());
        let mut b = Position {
            board: JobBoard::JustJoinIt,
            skills: vec!["C++".into(), "Java".into()],
            salary: Some(SalaryRange {
                contract: Contract::B2b,
                min: Some(120),
                max: Some(160),
                currency: "PLN".into(),
                period: PayPeriod::Hour,
            }),
            ..a.clone()
        };
        store.save_positions(a.board, "", false, 1, page(vec![a]))?;
        store.save_positions(b.board, "", false, 1, page(vec![b.clone()]))?;
        let mut q = PositionQuery {
            city: "lodz".into(),
            company: "ACM".into(),
            skill: "java".into(),
            seniority: "senior".into(),
            work_mode: Some(WorkMode::Hybrid),
            contract: Some(Contract::B2b),
            minimum_pln: Some(160),
            pay_period: Some(PayPeriod::Hour),
            ..query(PositionView::Available)
        };
        let found = store.positions(&q)?;
        assert_eq!(found.total, 1);
        assert_eq!(found.groups[0].listings.len(), 2);
        let first = &found.groups[0].listings[0];
        assert_eq!(first.board, b.board);
        assert_eq!(first.cities[0], "Łódź");
        assert_eq!(first.skills[0], "Java");
        q.skill = "JavaScript".into();
        assert_eq!(store.positions(&q)?.total, 0);
        q.skill = "c++".into();
        assert_eq!(store.positions(&q)?.total, 1);
        q.minimum_pln = Some(161);
        assert_eq!(store.positions(&q)?.total, 0);
        q.minimum_pln = Some(100);
        q.pay_period = Some(PayPeriod::Month);
        assert_eq!(store.positions(&q)?.total, 0);
        q.pay_period = Some(PayPeriod::Hour);
        b.salary.as_mut().unwrap().currency = "EUR".into();
        store.save_positions(b.board, "", false, 1, page(vec![b]))?;
        assert_eq!(store.positions(&q)?.total, 0);
        q.minimum_pln = None;
        q.salary_only = true;
        assert_eq!(store.positions(&q)?.total, 1);
        q.contract = Some(Contract::Employment);
        assert_eq!(store.positions(&q)?.total, 0);
        Ok(())
    }

    #[test]
    fn filters_apply_before_counts_and_limits_and_keep_the_search_cursor() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let board = JobBoard::NoFluffJobs;
        let mut a = listing(board, "one");
        a.work_mode = Some(WorkMode::Remote);
        a.skills.push("Java".into());
        let mut b = a.clone();
        b.external_id = "two".into();
        b.slug = "second".into();
        let mut c = listing(board, "three");
        c.skills.push("JavaScript".into());
        store.save_positions(board, "", true, 2, page(vec![a, b]))?;
        store.save_positions(board, "", false, 1, page(vec![c]))?;
        let mut q = PositionQuery {
            limit: 1,
            skill: "java".into(),
            ..Default::default()
        };
        let found = store.positions(&q)?;
        assert_eq!(found.total, 2);
        assert_eq!(found.groups.len(), 1);
        q.work_mode = Some(WorkMode::Remote);
        assert_eq!(store.positions(&q)?.syncs[0].page, 2);
        for (city, company, level) in [("Poznan", "", ""), ("", "Other", ""), ("", "", "junior")] {
            q.city = city.into();
            q.company = company.into();
            q.seniority = level.into();
            assert_eq!(store.positions(&q)?.total, 0);
        }
        q.seniority.clear();
        q.salary_only = true;
        assert_eq!(store.positions(&q)?.total, 0);
        q.salary_only = false;
        q.work_mode = Some(WorkMode::Hybrid);
        assert_eq!(store.positions(&q)?.total, 0);
        Ok(())
    }

    #[test]
    fn imports_are_incremental_across_restarts() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let data = store.data_dir().clone();
        let board = JobBoard::NoFluffJobs;
        let mut a = listing(board, "one");
        let first = "2024-01-01T00:00:00Z";
        let last = "2024-01-02T00:00:00Z";
        store.import_positions(board, "", false, 1, page(vec![a.clone(), a.clone()]), first)?;
        let before = store.positions(&query(PositionView::Available))?;
        assert_eq!(before.total, 1);
        let id = before.groups[0].id;
        store.dismiss_position(id, true)?;
        drop(store);
        let mut store = Store::open(data)?;
        a.salary = Some(SalaryRange {
            contract: crate::Contract::B2b,
            min: Some(100),
            max: None,
            currency: "PLN".into(),
            period: crate::PayPeriod::Hour,
        });
        a.slug = "new-slug".into();
        store.import_positions(
            board,
            "",
            false,
            2,
            page(vec![a.clone(), listing(board, "two")]),
            last,
        )?;
        store.save_positions(board, "", false, 1, page(vec![]))?;
        assert!(!store.board_due(board)?);
        let active = store.positions(&query(PositionView::Available))?;
        assert_eq!(active.total, 1);
        assert_eq!(active.syncs[0].page, 2);
        let hidden = store.positions(&query(PositionView::Dismissed))?;
        assert_eq!(hidden.groups[0].id, id);
        assert_eq!(hidden.groups[0].first_seen, first);
        assert_eq!(hidden.groups[0].last_seen, last);
        assert_eq!(hidden.groups[0].listings[0].slug, "new-slug");
        store.dismiss_position(id, false)?;
        a.external_id = "revised-id".into();
        store.save_positions(board, "database", false, 1, page(vec![a]))?;
        let limited = store.positions(&PositionQuery {
            limit: 1,
            ..query(PositionView::Available)
        })?;
        assert_eq!(limited.total, 2);
        assert_eq!(limited.groups.len(), 1);
        let changed = store.positions(&query(PositionView::SalaryChanged))?;
        assert_eq!(changed.total, 1);
        assert_eq!(changed.groups[0].salary_changed_at.as_deref(), Some(last));
        assert_eq!(store.positions(&query(PositionView::New))?.total, 0);
        let q = PositionQuery {
            keyword: "Database".into(),
            ..query(PositionView::Available)
        };
        assert_eq!(store.positions(&q)?.total, 1);
        Ok(())
    }

    #[test]
    fn match_across_runs_but_split_ambiguous_jobs() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let a = listing(JobBoard::NoFluffJobs, "1");
        let mut b = listing(JobBoard::JustJoinIt, "1");
        b.company = "ACME Sp. z o.o.".into();
        b.cities = vec!["Gdansk".into()];
        b.seniority = vec!["senior".into()];
        let q = query(PositionView::Available);
        store.save_positions(a.board, "", false, 1, page(vec![a.clone()]))?;
        store.save_positions(b.board, "", false, 1, page(vec![b.clone()]))?;
        let results = store.positions(&q)?;
        assert_eq!(results.total, 1);
        assert_eq!(results.groups[0].listings.len(), 2);
        assert_eq!(store.positions(&query(PositionView::New))?.total, 1);
        for different in [
            Position {
                title: "C# Developer".into(),
                ..b.clone()
            },
            Position {
                cities: vec!["Warsaw".into()],
                ..b.clone()
            },
            Position {
                seniority: vec!["junior".into()],
                ..b.clone()
            },
            Position {
                work_mode: Some(WorkMode::Onsite),
                ..b.clone()
            },
        ] {
            store.save_positions(b.board, "", false, 1, page(vec![different]))?;
            assert_eq!(store.positions(&q)?.total, 2);
            store.save_positions(b.board, "", false, 1, page(vec![b.clone()]))?;
            assert_eq!(store.positions(&q)?.total, 1);
        }
        store.save_positions(a.board, "", false, 2, page(vec![listing(a.board, "2")]))?;
        assert_eq!(store.positions(&q)?.total, 3);
        Ok(())
    }

    #[test]
    fn failed_import_rolls_back_and_only_confirmed_expiries_are_hidden() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let board = JobBoard::JustJoinIt;
        let a = listing(board, "1");
        store.save_positions(board, "", false, 1, page(vec![a.clone()]))?;
        let mut bad = listing(board, "3");
        bad.slug = "../invalid".into();
        assert!(
            store
                .save_positions(board, "", false, 2, page(vec![listing(board, "2"), bad]))
                .is_err()
        );
        let q = query(PositionView::Available);
        let result = store.positions(&q)?;
        assert_eq!(result.total, 1);
        assert_eq!(result.syncs[0].page, 1);
        let expired = Position {
            expires_at: Some("2020-03-01T00:00:00Z".into()),
            ..a.clone()
        };
        store.save_positions(board, "", false, 1, page(vec![expired]))?;
        assert_eq!(store.positions(&q)?.total, 0);
        assert_eq!(store.positions(&query(PositionView::Expired))?.total, 1);
        store.save_positions(board, "", false, 1, page(vec![a]))?;
        assert_eq!(store.positions(&q)?.total, 1);
        Ok(())
    }

    #[test]
    fn fuzzy_duplicates_point_to_an_earlier_active_row_across_searches() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let original = Position {
            title: "Senior React Developer".into(),
            skills: vec!["React".into(), "TypeScript".into()],
            ..listing(JobBoard::NoFluffJobs, "a")
        };
        let other = Position {
            title: "Senior Frontend Engineer (React)".into(),
            company: "Acme Sp. z o.o.".into(),
            ..listing(JobBoard::JustJoinIt, "b")
        };
        store.save_positions(original.board, "", false, 1, page(vec![original.clone()]))?;
        store.save_positions(other.board, "frontend", false, 1, page(vec![other.clone()]))?;
        let q = PositionQuery {
            keyword: "frontend".into(),
            board: Some(other.board),
            ..query(PositionView::Available)
        };
        let found = store.positions(&q)?;
        assert_eq!(found.total, 1);
        let flagged = &found.groups[0];
        assert_eq!(flagged.duplicate_of.as_ref().unwrap().slug, original.slug);
        store.dismiss_position(flagged.id, true)?;
        store.save_positions(other.board, "", false, 1, page(vec![other]))?;
        let available = store.positions(&query(PositionView::Available))?;
        assert_eq!(available.total, 1);
        assert!(available.groups[0].duplicate_of.is_none());
        assert_eq!(available.groups[0].listings[0].slug, original.slug);
        store.dismiss_position(flagged.id, false)?;
        store.dismiss_position(available.groups[0].id, true)?;
        assert!(store.positions(&q)?.groups[0].duplicate_of.is_none());
        Ok(())
    }

    #[test]
    fn shared_technology_does_not_override_different_roles() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let board = JobBoard::JustJoinIt;
        let jobs = [
            ("a", "Generative AI Systems Architect"),
            ("b", "Senior Platform Engineer - Generative AI"),
        ]
        .map(|(id, title)| Position {
            title: title.into(),
            skills: vec!["Generative AI".into(), "AWS".into()],
            ..listing(board, id)
        });
        store.save_positions(board, "", false, 1, page(jobs.into()))?;
        let results = store.positions(&query(PositionView::Available))?;
        assert_eq!(results.total, 2);
        assert!(results.groups.iter().all(|g| g.duplicate_of.is_none()));
        Ok(())
    }

    #[test]
    fn same_board_reposts_use_skills_and_comparable_pay_for_generic_titles() -> Result<()> {
        let (_dir, mut store) = temp_store();
        let board = JobBoard::NoFluffJobs;
        let salary = SalaryRange {
            contract: crate::Contract::B2b,
            min: Some(90),
            max: Some(120),
            currency: "PLN".into(),
            period: crate::PayPeriod::Hour,
        };
        let a = Position {
            title: "Senior Developer".into(),
            skills: vec!["React".into()],
            salary: Some(salary.clone()),
            ..listing(board, "1")
        };
        let b = Position {
            title: "Senior Developer".into(),
            skills: vec!["react".into()],
            salary: Some(SalaryRange {
                min: Some(100),
                max: Some(130),
                ..salary.clone()
            }),
            ..listing(board, "2")
        };
        let q = query(PositionView::Available);
        store.save_positions(board, "", false, 1, page(vec![a, b.clone()]))?;
        let results = store.positions(&q)?;
        assert_eq!(results.total, 2);
        assert!(results.groups[0].duplicate_of.is_none());
        assert!(results.groups[1].duplicate_of.is_some());
        for distinct in [
            Position {
                salary: Some(SalaryRange {
                    min: Some(190),
                    max: Some(220),
                    ..salary
                }),
                ..b.clone()
            },
            Position {
                company: "Another company".into(),
                ..b.clone()
            },
            Position {
                skills: vec!["SQL".into()],
                ..b.clone()
            },
            Position {
                seniority: vec!["Junior".into()],
                ..b.clone()
            },
            Position {
                work_mode: Some(WorkMode::Remote),
                ..b.clone()
            },
            Position {
                title: "Data Analyst".into(),
                ..b
            },
        ] {
            store.save_positions(board, "", false, 1, page(vec![distinct]))?;
            assert!(
                store
                    .positions(&q)?
                    .groups
                    .iter()
                    .all(|g| g.duplicate_of.is_none())
            );
        }
        Ok(())
    }
}

//! Read saved job groups without contacting any job boards.

use dejapply_core::{
    JobBoard, Position, PositionCursor, PositionGroup, PositionQuery, SalaryRange, Store, WorkMode,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchPositions {
    #[serde(flatten)]
    query: PositionQuery,
    /// Pass the previous nextCursor unchanged with the same filters. Omit for the first page.
    cursor: Option<PositionCursor>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedPositions {
    /// Count of matching positions across all pages, grouping cross-posts.
    total: u32,
    /// Null when no more matches remain.
    next_cursor: Option<PositionCursor>,
    positions: Vec<SavedPosition>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct SavedPosition {
    id: i64,
    title: String,
    company: String,
    cities: Vec<String>,
    work_mode: Option<WorkMode>,
    seniority: Vec<String>,
    skills: Vec<String>,
    /// The first source matches all filters and supplies the fields above. Other links may differ in pay or skills.
    sources: Vec<Source>,
    first_seen: String,
    last_seen: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    salary_changed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    applied_id: Option<i64>,
    /// Possible application match only.
    #[serde(skip_serializing_if = "Option::is_none")]
    similar_id: Option<i64>,
    /// Earlier posting flagged as a possible duplicate.
    #[serde(skip_serializing_if = "Option::is_none")]
    possible_duplicate_url: Option<String>,
    dismissed: bool,
    expired: bool,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Source {
    board: JobBoard,
    external_id: String,
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    salary_text: Option<String>,
    salary: Option<SalaryRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expires_at: Option<String>,
}

impl From<&Position> for Source {
    fn from(p: &Position) -> Self {
        Self {
            board: p.board,
            external_id: p.external_id.clone(),
            url: p.board.posting_url(&p.slug).unwrap_or_default(),
            category: p.category.clone(),
            salary_text: p.salary_text.clone(),
            salary: p.salary.clone(),
            expires_at: p.expires_at.clone(),
        }
    }
}

impl From<PositionGroup> for SavedPosition {
    fn from(group: PositionGroup) -> Self {
        let sources = group.listings.iter().map(Source::from).collect();
        let first = group
            .listings
            .into_iter()
            .next()
            .expect("group has a matching listing");
        Self {
            id: group.id,
            title: first.title,
            company: first.company,
            cities: first.cities,
            work_mode: first.work_mode,
            seniority: first.seniority,
            skills: first.skills,
            sources,
            first_seen: group.first_seen,
            last_seen: group.last_seen,
            salary_changed_at: group.salary_changed_at,
            applied_id: group.applied_id,
            similar_id: group.similar_id,
            possible_duplicate_url: group
                .duplicate_of
                .and_then(|p| p.board.posting_url(&p.slug)),
            dismissed: group.dismissed,
            expired: group.expired,
        }
    }
}

impl SearchPositions {
    pub(crate) fn search(mut self, store: &Store) -> Result<SavedPositions, String> {
        let limit = self.query.limit;
        if !(1..=50).contains(&limit) {
            return Err("limit must be between 1 and 50.".into());
        }
        if self.query.pay_period.is_some() && self.query.minimum_pln.is_none() {
            return Err("payPeriod requires a minimumPln amount.".into());
        }
        // Look ahead by one group to decide whether to offer another page.
        self.query.limit += 1;
        let mut results = store
            .positions_after(&self.query, self.cursor.as_ref())
            .map_err(|err| err.to_string())?;
        let next_cursor = if results.groups.len() > limit as usize {
            results.groups.pop();
            results.groups.last().map(|last| PositionCursor {
                first_seen: last.first_seen.clone(),
                id: last.id,
            })
        } else {
            None
        };
        Ok(SavedPositions {
            total: results.total,
            next_cursor,
            positions: results
                .groups
                .into_iter()
                .map(SavedPosition::from)
                .collect(),
        })
    }
}

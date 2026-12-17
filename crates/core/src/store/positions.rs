//! Public listings are transient. Comparing them with the journal never records an application.
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::normalize::{company_key, fold, title_key, url_key};
use crate::{Result, SalaryRange, Store, WorkMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobBoard {
    NoFluffJobs,
    JustJoinIt,
}

impl JobBoard {
    fn from_source(source: &str) -> Option<Self> {
        match fold(source).replace(' ', "").as_str() {
            "nofluffjobs" | "nofluffjobscom" | "nfj" => Some(Self::NoFluffJobs),
            "justjoinit" | "jjit" => Some(Self::JustJoinIt),
            _ => None,
        }
    }

    pub fn posting_url(self, slug: &str) -> Option<String> {
        if slug.is_empty()
            || !slug
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        {
            return None;
        }
        let base = match self {
            Self::NoFluffJobs => "https://nofluffjobs.com/pl/job/",
            Self::JustJoinIt => "https://justjoin.it/job-offer/",
        };
        Some(format!("{base}{slug}"))
    }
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
    pub salary: Option<SalaryRange>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PositionPage {
    pub listings: Vec<Position>,
    pub has_more: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PositionGroup {
    pub listings: Vec<Position>,
    pub applied_id: Option<i64>,
    pub similar_id: Option<i64>,
}

// Preserve seniority and punctuation (C, C# and C++ are different jobs). Never
// collapse two distinct IDs from one board just because their descriptions match.
#[derive(PartialEq, Eq, Hash)]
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

impl Store {
    /// Read only matching keys, once per batch. A company/title match is a hint, never proof.
    pub fn group_positions(&self, listings: Vec<Position>) -> Result<Vec<PositionGroup>> {
        let mut urls = HashMap::new();
        let mut ids = HashMap::new();
        let mut roles = HashMap::new();
        let mut statement = self.conn.prepare(
            "SELECT id, url_key, source, external_id, company_key, agency_key, title_key
             FROM applications ORDER BY applied_on, id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            if let Some(url) = row.get::<_, Option<String>>(1)? {
                // Both the international and Polish links point to the same posting.
                let key = match url.strip_prefix("nofluffjobs.com/job/") {
                    Some(slug) => format!("nofluffjobs.com/pl/job/{slug}"),
                    None => url,
                };
                urls.insert(key, id);
            }
            if let Some(board) = row
                .get::<_, Option<String>>(2)?
                .as_deref()
                .and_then(JobBoard::from_source)
                && let Some(external) = row.get::<_, Option<String>>(3)?
            {
                ids.insert((board, external), id);
            }
            for column in [4, 5] {
                if let Some(company) = row.get::<_, Option<String>>(column)? {
                    roles.insert((company, row.get::<_, String>(6)?), id);
                }
            }
        }

        let mut groups: Vec<PositionGroup> = Vec::new();
        let mut seen_ids = HashSet::new();
        let mut seen_urls = HashSet::new();
        let mut candidates: HashMap<GroupKey, Vec<usize>> = HashMap::new();
        for p in listings {
            let Some(url) = p.board.posting_url(&p.slug) else {
                continue;
            };
            let url = url_key(&url);
            let id = (p.board, p.external_id.clone());
            if !seen_ids.insert(id.clone()) || !seen_urls.insert(url.clone()) {
                continue;
            }
            let applied = urls.get(&url).or_else(|| ids.get(&id)).copied();
            let similar = roles
                .get(&(company_key(&p.company), title_key(&p.title)))
                .copied();
            if let Some(key) = group_key(&p) {
                candidates.entry(key).or_default().push(groups.len());
            }
            groups.push(PositionGroup {
                listings: vec![p],
                applied_id: applied,
                similar_id: similar,
            });
        }
        // An ambiguous many-to-one match should not pair two arbitrary openings.
        for indices in candidates.values() {
            if let &[first, second] = indices.as_slice() {
                let (before, after) = groups.split_at_mut(second);
                let (a, b) = (&mut before[first], &mut after[0]);
                if a.listings[0].board != b.listings[0].board {
                    a.listings.append(&mut b.listings);
                    a.applied_id = a.applied_id.or(b.applied_id);
                    a.similar_id = a.similar_id.or(b.similar_id);
                }
            }
        }
        groups.retain(|group| !group.listings.is_empty());
        Ok(groups)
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
            salary: None,
        }
    }

    #[test]
    fn collapse_repeats_keep_cross_board_links_and_separate_ambiguous_jobs() -> Result<()> {
        let (_dir, store) = temp_store();
        let a = listing(JobBoard::NoFluffJobs, "1");
        let mut b = listing(JobBoard::JustJoinIt, "1");
        b.company = "ACME Sp. z o.o.".into();
        b.cities = vec!["Gdansk".into()];
        b.seniority = vec!["senior".into()];
        let same_url = Position {
            external_id: "other".into(),
            ..a.clone()
        };
        let same_id = Position {
            slug: "alias".into(),
            ..a.clone()
        };
        let grouped = store.group_positions(vec![a.clone(), same_url, same_id, b.clone()])?;
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].listings.len(), 2);
        let another = listing(JobBoard::NoFluffJobs, "2");
        assert_eq!(
            store
                .group_positions(vec![a.clone(), another, b.clone()])?
                .len(),
            3
        );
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
                ..b
            },
        ] {
            assert_eq!(store.group_positions(vec![a.clone(), different])?.len(), 2);
        }
        Ok(())
    }

    #[test]
    fn distinguish_exact_postings_from_similar_history() -> Result<()> {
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
        for (board, id, applied) in [
            (JobBoard::NoFluffJobs, "1", true),
            (JobBoard::NoFluffJobs, "abc", true),
            (JobBoard::JustJoinIt, "abc", false),
        ] {
            let groups = store.group_positions(vec![listing(board, id)])?;
            assert_eq!(groups[0].applied_id, applied.then_some(saved.id));
            if !applied {
                assert_eq!(groups[0].similar_id, Some(saved.id));
            }
        }
        Ok(())
    }
}

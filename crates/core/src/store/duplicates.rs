use super::{Store, clean};
use crate::normalize::{
    SIMILAR_TITLE, companies_similar, company_key, title_key, title_similarity, url_key,
};
use crate::{DuplicateMatch, DuplicateQuery, Error, MatchReason, Result};

/// The normalized fields of an earlier application that duplicate checks compare.
struct Candidate {
    id: i64,
    company_key: Option<String>,
    agency_key: Option<String>,
    title_key: String,
    url_key: Option<String>,
    source: Option<String>,
    external_id: Option<String>,
}

impl Store {
    /// Earlier applications that may be the same company or position, likely duplicates
    /// first, then most recent.
    pub fn check_applied(&self, query: &DuplicateQuery) -> Result<Vec<DuplicateMatch>> {
        let key = |text: &Option<String>, f: fn(&str) -> String| {
            clean(text.clone()).map(|t| f(&t)).filter(|k| !k.is_empty())
        };
        let company = key(&query.company, company_key);
        let agency = key(&query.agency, company_key);
        let title = key(&query.title, title_key);
        let url = key(&query.posting_url, url_key);
        let posting_id = clean(query.source.clone())
            .zip(clean(query.external_id.clone()))
            .map(|(source, id)| (source.to_lowercase(), id));
        if company.is_none() && agency.is_none() && url.is_none() && posting_id.is_none() {
            return Err(Error::invalid(
                "give a company, an agency, a posting URL, or a source with its posting id",
            ));
        }

        let mut statement = self.conn.prepare(
            "SELECT id, company_key, agency_key, title_key, url_key, source, external_id
             FROM applications",
        )?;
        let candidates = statement.query_map([], |row| {
            Ok(Candidate {
                id: row.get(0)?,
                company_key: row.get(1)?,
                agency_key: row.get(2)?,
                title_key: row.get(3)?,
                url_key: row.get(4)?,
                source: row.get(5)?,
                external_id: row.get(6)?,
            })
        })?;

        let mut matches = Vec::new();
        for candidate in candidates {
            let candidate = candidate?;
            let mut reasons = Vec::new();
            if url.is_some() && url == candidate.url_key {
                reasons.push(MatchReason::SameUrl);
            }
            if let (Some((source, id)), Some(c_source), Some(c_id)) =
                (&posting_id, &candidate.source, &candidate.external_id)
                && *source == c_source.to_lowercase()
                && id == c_id
            {
                reasons.push(MatchReason::SamePostingId);
            }
            let company_reason = match (&company, &candidate.company_key) {
                (Some(a), Some(b)) if a == b => Some(MatchReason::SameCompany),
                (Some(a), Some(b)) if companies_similar(a, b) => Some(MatchReason::SimilarCompany),
                _ => None,
            };
            reasons.extend(company_reason);
            let same_agency =
                matches!((&agency, &candidate.agency_key), (Some(a), Some(b)) if a == b);
            if same_agency {
                reasons.push(MatchReason::SameAgency);
            }
            let similar_title = title
                .as_deref()
                .is_some_and(|t| title_similarity(t, &candidate.title_key) >= SIMILAR_TITLE);

            let same_posting = reasons.contains(&MatchReason::SameUrl)
                || reasons.contains(&MatchReason::SamePostingId);
            // Agencies post many roles, so an agency alone is only a match with a similar title.
            let relevant =
                same_posting || company_reason.is_some() || (same_agency && similar_title);
            if !relevant {
                continue;
            }
            if similar_title {
                reasons.push(MatchReason::SimilarTitle);
            }
            let likely_duplicate =
                same_posting || ((company_reason.is_some() || same_agency) && similar_title);
            matches.push(DuplicateMatch {
                application: self.summary(candidate.id)?,
                reasons,
                likely_duplicate,
            });
        }

        matches.sort_by(|a, b| {
            b.likely_duplicate
                .cmp(&a.likely_duplicate)
                .then_with(|| b.application.applied_on.cmp(&a.application.applied_on))
                .then_with(|| b.application.id.cmp(&a.application.id))
        });
        Ok(matches)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temp_store;
    use super::*;
    use crate::{NewApplication, Origin};

    fn record(store: &mut Store, new: NewApplication) {
        let outcome = store
            .record_application(new, true, Origin::Mcp)
            .expect("record");
        assert!(outcome.recorded);
    }

    #[test]
    fn matches_by_url_posting_id_company_and_agency() -> Result<()> {
        let (_dir, mut store) = temp_store();
        record(
            &mut store,
            NewApplication {
                company: Some("Allegro.pl sp. z o.o.".into()),
                title: "Senior Rust Developer".into(),
                posting_url: Some("https://www.linkedin.com/jobs/view/123/?trk=feed".into()),
                source: Some("LinkedIn".into()),
                external_id: Some("123".into()),
                ..Default::default()
            },
        );
        record(
            &mut store,
            NewApplication {
                agency: Some("Hays".into()),
                title: "Backend Engineer".into(),
                ..Default::default()
            },
        );

        let check = |q: DuplicateQuery| store.check_applied(&q);

        let by_url = check(DuplicateQuery {
            posting_url: Some("https://linkedin.com/jobs/view/123".into()),
            ..Default::default()
        })?;
        assert_eq!(by_url[0].reasons, [MatchReason::SameUrl]);
        assert!(by_url[0].likely_duplicate);

        let by_id = check(DuplicateQuery {
            source: Some("linkedin".into()),
            external_id: Some("123".into()),
            ..Default::default()
        })?;
        assert!(by_id[0].likely_duplicate);

        let company_only = check(DuplicateQuery {
            company: Some("ALLEGRO".into()),
            ..Default::default()
        })?;
        assert_eq!(company_only[0].reasons, [MatchReason::SameCompany]);
        assert!(!company_only[0].likely_duplicate);

        let same_role = check(DuplicateQuery {
            company: Some("Allegro Tech".into()),
            title: Some("Rust Engineer".into()),
            ..Default::default()
        })?;
        assert_eq!(
            same_role[0].reasons,
            [MatchReason::SimilarCompany, MatchReason::SimilarTitle]
        );
        assert!(same_role[0].likely_duplicate);

        let agency_other_role = check(DuplicateQuery {
            agency: Some("Hays".into()),
            title: Some("Data Analyst".into()),
            ..Default::default()
        })?;
        assert!(
            agency_other_role.is_empty(),
            "an agency alone isn't a match"
        );

        let agency_same_role = check(DuplicateQuery {
            agency: Some("Hays Poland".into()),
            title: Some("Backend Developer".into()),
            ..Default::default()
        })?;
        assert!(
            agency_same_role.is_empty(),
            "agency names must match exactly"
        );
        let agency_same_role = check(DuplicateQuery {
            agency: Some("HAYS".into()),
            title: Some("Backend Developer".into()),
            ..Default::default()
        })?;
        assert!(agency_same_role[0].likely_duplicate);

        assert!(
            check(DuplicateQuery {
                title: Some("Developer".into()),
                ..Default::default()
            })
            .is_err()
        );
        Ok(())
    }
}

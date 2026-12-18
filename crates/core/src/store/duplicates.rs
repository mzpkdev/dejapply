use super::{Store, clean, positions::posting_identity};
use crate::normalize::{
    SIMILAR_TITLE, companies_similar, company_key, title_key, title_similarity, url_key,
};
use crate::{ApplicationCheck, JobBoard, ListingAlias};
use crate::{DuplicateMatch, DuplicateQuery, Error, MatchReason, Result};

#[derive(Default)]
struct Keys {
    company: Option<String>,
    agency: Option<String>,
    title: String,
    urls: Vec<String>,
    postings: Vec<(String, String)>,
}

impl Keys {
    fn url(&mut self, key: String) {
        if let Some((board, slug)) = posting_identity(&key)
            && let Some(id) = board.path_id(slug)
        {
            self.postings.push((board.as_str().into(), id.into()));
        }
        self.urls.push(key);
    }

    fn listing(&mut self, url: Option<&str>, source: Option<&str>, external: Option<&str>) {
        if let Some(raw) = url.map(str::trim).filter(|s| !s.is_empty()) {
            self.url(url_key(raw));
        }
        if let (Some(source), Some(id)) = (
            source.map(str::trim).filter(|s| !s.is_empty()),
            external.map(str::trim).filter(|s| !s.is_empty()),
        ) {
            let source = JobBoard::from_source(source)
                .map(|b| b.as_str().to_owned())
                .unwrap_or_else(|| source.to_lowercase());
            self.postings.push((source, id.to_owned()));
        }
    }

    fn aliases(&mut self, aliases: &[ListingAlias]) {
        for alias in aliases {
            self.listing(
                alias.posting_url.as_deref(),
                alias.source.as_deref(),
                alias.external_id.as_deref(),
            );
        }
    }

    fn compare(&self, other: &Self) -> Option<(Vec<MatchReason>, bool)> {
        let mut reasons = Vec::new();
        if self.urls.iter().any(|url| other.urls.contains(url)) {
            reasons.push(MatchReason::SameUrl);
        }
        if self
            .postings
            .iter()
            .any(|posting| other.postings.contains(posting))
        {
            reasons.push(MatchReason::SamePostingId);
        }
        let same_posting = !reasons.is_empty();
        let company_reason = match (&self.company, &other.company) {
            (Some(a), Some(b)) if a == b => Some(MatchReason::SameCompany),
            (Some(a), Some(b)) if companies_similar(a, b) => Some(MatchReason::SimilarCompany),
            _ => None,
        };
        reasons.extend(company_reason);
        let same_agency = self.agency.is_some() && self.agency == other.agency;
        if same_agency {
            reasons.push(MatchReason::SameAgency);
        }
        let similar_title =
            !self.title.is_empty() && title_similarity(&self.title, &other.title) >= SIMILAR_TITLE;
        if !same_posting && company_reason.is_none() && !(same_agency && similar_title) {
            return None;
        }
        if similar_title {
            reasons.push(MatchReason::SimilarTitle);
        }
        Some((reasons, same_posting || similar_title))
    }
}

impl Store {
    pub fn check_applied(&self, query: &DuplicateQuery) -> Result<ApplicationCheck> {
        let tx = self.conn.unchecked_transaction()?;
        let check = self.check_listings(query, &[])?;
        tx.commit()?;
        Ok(check)
    }

    pub(super) fn check_listings(
        &self,
        query: &DuplicateQuery,
        aliases: &[ListingAlias],
    ) -> Result<ApplicationCheck> {
        let key = |value: &Option<String>| {
            clean(value.clone())
                .map(|v| company_key(&v))
                .filter(|k| !k.is_empty())
        };
        let mut keys = Keys {
            company: key(&query.company),
            agency: key(&query.agency),
            title: title_key(query.title.as_deref().unwrap_or_default()),
            ..Default::default()
        };
        keys.listing(
            query.posting_url.as_deref(),
            query.source.as_deref(),
            query.external_id.as_deref(),
        );
        keys.aliases(aliases);
        if keys.company.is_none()
            && keys.agency.is_none()
            && keys.urls.is_empty()
            && keys.postings.is_empty()
        {
            return Err(Error::invalid(
                "give a company, an agency, a posting URL, or a source with its posting id",
            ));
        }
        let mut stmt = self.conn.prepare(
            "SELECT a.id, a.company_key, a.agency_key, a.title_key, a.url_key,
                    a.source, a.external_id, s.aliases
             FROM applications a LEFT JOIN submission_attempts s ON s.application_id=a.id",
        )?;
        let mut rows = stmt.query([])?;
        let mut matches = Vec::new();
        while let Some(row) = rows.next()? {
            let mut other = Keys {
                company: row.get(1)?,
                agency: row.get(2)?,
                title: row.get(3)?,
                ..Default::default()
            };
            if let Some(key) = row.get::<_, Option<String>>(4)? {
                other.url(key);
            }
            other.listing(
                None,
                row.get::<_, Option<String>>(5)?.as_deref(),
                row.get::<_, Option<String>>(6)?.as_deref(),
            );
            if let Some(raw) = row.get::<_, Option<String>>(7)? {
                other.aliases(&serde_json::from_str::<Vec<ListingAlias>>(&raw)?);
            }
            if let Some((reasons, likely_duplicate)) = keys.compare(&other) {
                matches.push(DuplicateMatch {
                    application: self.summary(row.get(0)?)?,
                    reasons,
                    likely_duplicate,
                });
            }
        }
        matches.sort_by(|a, b| {
            b.likely_duplicate
                .cmp(&a.likely_duplicate)
                .then_with(|| b.application.applied_on.cmp(&a.application.applied_on))
                .then_with(|| b.application.id.cmp(&a.application.id))
        });
        let mut pending = self.pending_applications()?;
        pending.retain(|attempt| {
            let mut other = Keys {
                company: key(&attempt.company),
                agency: key(&attempt.agency),
                title: title_key(&attempt.title),
                ..Default::default()
            };
            other.aliases(&attempt.aliases);
            keys.compare(&other).is_some_and(|(_, likely)| likely)
        });
        Ok(ApplicationCheck { matches, pending })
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

        let check = |q: DuplicateQuery| store.check_applied(&q).map(|result| result.matches);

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

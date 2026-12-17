//! Public SEO pages expose a limited offer snapshot. The interactive results page
//! loads its listings in JavaScript, and its paging parameters do not affect SSR.
use super::*;

pub(super) fn search_url(keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    if page != 1 {
        return Err("Solid.jobs exposes one public results snapshot per search.".into());
    }
    let key = keyword.trim().to_lowercase();
    let category = match key.as_str() {
        "java" | "java developer" => Some("java-developer"),
        "python" | "python developer" => Some("python-developer"),
        "javascript" | "javascript developer" => Some("javascript-developer"),
        ".net" | "dotnet" | "c#" => Some("dotnet-developer"),
        "php" | "php developer" => Some("php-developer"),
        "react" | "react developer" => Some("react-developer"),
        "angular" | "angular developer" => Some("angular-developer"),
        "devops" => Some("devops"),
        "data science" => Some("data-science"),
        "frontend" | "frontend developer" => Some("frontend-developer"),
        _ => None,
    };
    let slug = match (category, remote) {
        (Some(category), true) => format!("{category}-praca-zdalna"),
        (Some(category), false) => category.to_owned(),
        (None, true) => "praca-zdalna-it".into(),
        (None, false) => "it".into(),
    };
    let mut url = Url::parse(&format!("https://solid.jobs/praca/{slug}")).unwrap();
    // Free text is filtered from the snapshot locally. SSR ignores searchTerm.
    if category.is_none() && !key.is_empty() {
        url.query_pairs_mut()
            .append_pair("searchTerm", keyword.trim());
    }
    Ok(url)
}

pub(super) fn parse(html: &str, url: &Url, _page: u32) -> Result<PositionPage, &'static str> {
    let doc = Document::from(html);
    let state: Value =
        serde_json::from_str(&doc.select("script#ng-state").text()).map_err(|_| INVALID)?;
    let body = state
        .as_object()
        .and_then(|state| {
            state
                .values()
                .map(|value| &value["b"])
                .find(|body| body["offers"].is_array())
        })
        .ok_or(INVALID)?;
    let rows = body["offers"].as_array().ok_or(INVALID)?;
    let mut listings: Vec<_> = rows
        .iter()
        .filter_map(|row| {
            let id = row["id"].as_u64()?.to_string();
            let slug = format!("{id}/{}", row["jobOfferUrl"].as_str()?);
            let salary = &row["salaryRange"];
            let mut p = position(
                JobBoard::SolidJobs,
                &row["jobTitle"],
                &row["companyName"],
                &Value::String(slug),
                &Value::String(id),
            )?;
            p.work_mode = match row["remotePossible"].as_str() {
                Some("W całości" | "Możliwa w całości") => Some(WorkMode::Remote),
                Some("Hybrydowo" | "Możliwa częściowo") => Some(WorkMode::Hybrid),
                Some("Brak") => Some(WorkMode::Onsite),
                _ => None,
            };
            if let Some(city) = row["companyCity"].as_str().filter(|s| !s.trim().is_empty()) {
                p.cities.push(city.into());
            }
            if let Some(level) = row["experienceLevel"].as_str() {
                p.seniority.push(
                    match level {
                        "Regular" => "Mid",
                        "Staż" => "Trainee",
                        other => other,
                    }
                    .into(),
                );
            }
            p.skills = row["requiredSkills"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|skill| skill["name"].as_str().map(str::to_owned))
                .collect();
            p.expires_at = row["validTo"].as_str().map(str::to_owned);
            let normalized = serde_json::json!({
                "from":salary["lowerBound"], "to":salary["upperBound"],
                "currency":salary["currency"], "period":salary["salaryPeriod"],
                "type":match salary["employmentType"].as_str() {
                    Some("B2B") => "b2b", Some("Umowa o pracę") => "permanent",
                    Some("Umowa zlecenie") => "mandate", _ => "other",
                }
            });
            p.salary = salary_range(&normalized, "period");
            Some(p)
        })
        .collect();
    if listings.is_empty() && !rows.is_empty() {
        return Err(INVALID);
    }
    if let Some((_, keyword)) = url.query_pairs().find(|(key, _)| key == "searchTerm") {
        let keyword = keyword.to_lowercase();
        listings.retain(|p| {
            let text = format!("{} {} {}", p.title, p.company, p.skills.join(" ")).to_lowercase();
            keyword.split_whitespace().all(|word| text.contains(word))
        });
    }
    // A total count on the landing page includes results unavailable in its SSR.
    Ok(PositionPage {
        listings,
        has_more: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        format!(
            r#"<script id="ng-state" type="application/json">{}</script>"#,
            serde_json::json!({
                "snapshot":{"b":{"offers":[{
                    "id":123,"jobOfferUrl":"acme-react-developer","jobTitle":"React Developer",
                    "companyName":"Acme","companyCity":"Gdańsk","remotePossible":"Możliwa w całości",
                    "experienceLevel":"Regular","requiredSkills":[{"name":"React"},{"name":"TypeScript"}],
                    "validTo":"2027-01-17T20:30:03+01:00",
                    "salaryRange":{"lowerBound":100,"upperBound":150,"currency":"PLN","employmentType":"B2B","salaryPeriod":"Hour"}
                }],"totalOfferCount":1000}},
                "unrelated":{"b":{"topHighestSalaryOffers":[{"id":999}]}}
            })
        )
    }

    #[test]
    fn snapshot_preserves_identity_pay_and_mode_without_fabricated_pagination() {
        let result = parse(&fixture(), &search_url("React", false, 1).unwrap(), 1).unwrap();
        assert_eq!(result.listings.len(), 1);
        assert!(!result.has_more);
        let p = &result.listings[0];
        assert_eq!(p.external_id, "123");
        assert_eq!(p.slug, "123/acme-react-developer");
        assert_eq!(p.work_mode, Some(WorkMode::Remote));
        assert_eq!(p.seniority, ["Mid"]);
        assert_eq!(p.skills, ["React", "TypeScript"]);
        assert_eq!(p.cities, ["Gdańsk"]);
        assert_eq!(p.salary.as_ref().unwrap().period, PayPeriod::Hour);
        assert_eq!(p.salary.as_ref().unwrap().min, Some(100));
        assert!(p.expires_at.is_some());
    }

    #[test]
    fn unknown_keywords_filter_snapshot_and_broken_state_is_an_error() {
        assert!(
            parse(&fixture(), &search_url("nonexistent", false, 1).unwrap(), 1)
                .unwrap()
                .listings
                .is_empty()
        );
        assert!(parse("oops", &search_url("", false, 1).unwrap(), 1).is_err());
        let empty = r#"<script id="ng-state">{"snapshot":{"b":{"offers":[]}}}</script>"#;
        assert!(
            parse(empty, &search_url("", false, 1).unwrap(), 1)
                .unwrap()
                .listings
                .is_empty()
        );
        assert!(search_url("", false, 2).is_err());
        assert_eq!(
            search_url("java", true, 1).unwrap().path(),
            "/praca/java-developer-praca-zdalna"
        );
    }
}

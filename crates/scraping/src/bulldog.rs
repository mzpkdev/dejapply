//! Public Bulldogjob search pages serialize listings and their pagination state.
use super::*;

pub(super) fn search_url(keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    let mut url = Url::parse("https://bulldogjob.pl/companies/jobs").unwrap();
    // Bulldogjob's search control selects technology tags rather than free text.
    if !keyword.trim().is_empty() || remote || page > 1 {
        let mut path = url.path_segments_mut().map_err(|_| INVALID)?;
        path.push("s");
        if !keyword.trim().is_empty() {
            path.push(&format!("skills,{}", keyword.trim()));
        }
        if remote {
            path.push("city,Remote");
        }
        if page > 1 {
            path.push(&format!("page,{page}"));
        }
    }
    Ok(url)
}

pub(super) fn parse(html: &str, _url: &Url, page: u32) -> Result<PositionPage, &'static str> {
    let doc = Document::from(html);
    let data = next_data(&doc)?;
    let props = &data["props"]["pageProps"];
    let state = &props["slugState"];
    if state["page"].as_u64() != Some(u64::from(page)) {
        return Err("The board returned a different page.");
    }
    let size = state["perPage"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or(INVALID)?;
    let total = props["totalCount"].as_u64().ok_or(INVALID)?;
    let rows = props["jobs"].as_array().ok_or(INVALID)?;
    let listings = rows.iter().filter_map(listing).collect();
    let more = u64::from(page).saturating_mul(size) < total
        && doc
            .select(r#"button[aria-label="Go to next page"]:not([disabled]):not([aria-disabled="true"])"#)
            .exists();
    checked_page(listings, rows.len(), more)
}

fn listing(row: &Value) -> Option<Position> {
    let slug = row["id"].as_str()?;
    let (id, _) = slug.split_once('-')?;
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut p = position(
        JobBoard::Bulldogjob,
        &row["position"],
        &row["company"]["name"],
        &row["id"],
        &Value::String(id.into()),
    )?;
    // False means no full remote option. It does not distinguish hybrid from onsite.
    p.work_mode = (row["remote"] == true).then_some(WorkMode::Remote);
    p.cities = row["city"]
        .as_str()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("remote"))
        .map(str::to_owned)
        .collect();
    if let Some(level) = row["experienceLevel"].as_str() {
        p.seniority.push(
            match level {
                "medium" => "Mid",
                "junior" => "Junior",
                "senior" => "Senior",
                "lead" => "Lead",
                other => other,
            }
            .into(),
        );
    }
    p.skills = strings(&row["technologyTags"]);
    // Search pages omit the pay period and may combine contracts into one range.
    // Keep the source link rather than infer monthly pay from that display string.
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(page: u32, total: u32, jobs: Value) -> String {
        format!(
            r#"<button aria-label="Go to next page"></button><script id="__NEXT_DATA__">{}</script>"#,
            serde_json::json!({"props":{"pageProps":{
                "slugState":{"page":page,"perPage":50},"totalCount":total,"jobs":jobs
            }}})
        )
    }

    #[test]
    fn remote_and_technology_search_use_public_filters() {
        let url = search_url("C# / React", true, 2).unwrap();
        assert_eq!(
            url.path(),
            "/companies/jobs/s/skills,C%23%20%2F%20React/city,Remote/page,2"
        );
        assert_eq!(url.query(), None);
        assert_eq!(
            search_url("", false, 1).unwrap().as_str(),
            "https://bulldogjob.pl/companies/jobs"
        );
    }

    #[test]
    fn jobs_keep_identity_and_known_metadata_without_inventing_pay_periods() {
        let data = html(
            1,
            60,
            serde_json::json!([{
                "id":"123-react-developer", "position":"React Developer", "company":{"name":"Acme"},
                "remote":true,"city":"Warsaw, Sofia","experienceLevel":"medium",
                "technologyTags":["React","TypeScript"],"showSalary":true,
                "denominatedSalaryLong":{"money":"10 000 - 20 000","currency":"PLN"}
            }]),
        );
        let url = search_url("", false, 1).unwrap();
        let page = parse(&data, &url, 1).unwrap();
        assert!(page.has_more);
        let p = &page.listings[0];
        assert_eq!(p.external_id, "123");
        assert_eq!(p.slug, "123-react-developer");
        assert_eq!(p.company, "Acme");
        assert_eq!(p.work_mode, Some(WorkMode::Remote));
        assert_eq!(p.cities, ["Warsaw", "Sofia"]);
        assert_eq!(p.seniority, ["Mid"]);
        assert_eq!(p.skills, ["React", "TypeScript"]);
        assert!(p.salary.is_none());
        assert!(parse(&data, &url, 2).is_err());
        assert!(
            !parse(
                &data.replace("button aria", "button disabled aria"),
                &url,
                1
            )
            .unwrap()
            .has_more
        );
    }

    #[test]
    fn empty_results_are_distinct_from_broken_data() {
        let url = search_url("", false, 1).unwrap();
        let page = parse(&html(1, 0, serde_json::json!([])), &url, 1).unwrap();
        assert!(page.listings.is_empty());
        assert!(!page.has_more);
        assert!(parse("<h1>Unavailable</h1>", &url, 1).is_err());
        assert!(parse(&html(1, 1, serde_json::json!([{"id":"oops"}])), &url, 1).is_err());
    }
}

//! The public search page embeds its exact results and page count in Next.js state.
use super::*;

pub(super) fn search_url(keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    let mut url = Url::parse(if remote {
        "https://theprotocol.it/filtry/zdalna;rw"
    } else {
        "https://theprotocol.it/praca"
    })
    .unwrap();
    if !keyword.trim().is_empty() {
        url.query_pairs_mut().append_pair("kw", keyword.trim());
    }
    if page > 1 {
        url.query_pairs_mut()
            .append_pair("pageNumber", &page.to_string());
    }
    Ok(url)
}

pub(super) fn parse(html: &str, _url: &Url, page: u32) -> Result<PositionPage, &'static str> {
    let doc = Document::from(html);
    let data = next_data(&doc)?;
    let response = &data["props"]["pageProps"]["offersResponse"];
    let actual = response["page"]["number"].as_u64().ok_or(INVALID)?;
    if actual != u64::from(page) {
        return Err("The board returned a different page.");
    }
    let pages = response["page"]["count"].as_u64().ok_or(INVALID)?;
    let rows = response["offers"].as_array().ok_or(INVALID)?;
    let listings = rows
        .iter()
        .filter_map(|row| {
            position(
                JobBoard::TheProtocol,
                &row["title"],
                &row["employer"],
                &row["offerUrlName"],
                &row["id"],
            )
            .map(|mut p| {
                p.cities = cities(&row["workplace"]);
                p.skills = strings(&row["technologies"]);
                p.seniority = row["positionLevels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|level| level["value"].as_str().map(str::to_owned))
                    .collect();
                let modes = strings(&row["workModes"]);
                // Offers can permit several modes. Remote remains valid for the remote filter.
                p.work_mode = if modes
                    .iter()
                    .any(|m| matches!(m.as_str(), "zdalna" | "remote"))
                {
                    Some(WorkMode::Remote)
                } else if modes
                    .iter()
                    .any(|m| matches!(m.as_str(), "hybrydowa" | "hybrid"))
                {
                    Some(WorkMode::Hybrid)
                } else if modes
                    .iter()
                    .any(|m| matches!(m.as_str(), "stacjonarna" | "full office"))
                {
                    Some(WorkMode::Onsite)
                } else {
                    None
                };
                p.salary = row["typesOfContracts"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find_map(protocol_salary);
                p
            })
        })
        .collect();
    checked_page(listings, rows.len(), actual < pages)
}

fn protocol_salary(contract: &Value) -> Option<SalaryRange> {
    let salary = &contract["salary"];
    let amount = |value: &Value| {
        value
            .as_f64()
            .filter(|n| *n > 0. && *n <= u32::MAX as f64)
            .map(|n| n.round() as u32)
    };
    let min = amount(&salary["from"]);
    let max = amount(&salary["to"]);
    if min.is_none() && max.is_none() {
        return None;
    }
    let currency = match salary["currencySymbol"].as_str()? {
        "zł" | "PLN" => "PLN",
        "€" | "EUR" => "EUR",
        "$" | "USD" => "USD",
        other => other,
    };
    Some(SalaryRange {
        min,
        max,
        currency: currency.into(),
        contract: match contract["id"].as_u64()? {
            0 => Contract::Employment,
            2 => Contract::Mandate,
            3 => Contract::B2b,
            _ => Contract::Other,
        },
        period: match salary["timeUnitId"].as_u64()? {
            0 => PayPeriod::Month,
            1 => PayPeriod::Hour,
            _ => return None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(offers: Value, actual: u32, pages: u32) -> String {
        format!(
            r#"<script id="__NEXT_DATA__" type="application/json">{}</script>"#,
            json!({"props":{"pageProps":{"offersResponse":{
                "offers":offers,"page":{"number":actual,"count":pages}
            }}}})
        )
    }

    #[test]
    fn protocol_preserves_identity_salary_and_remote_options() {
        let id = "01000000-7263-6b8a-62c5-08df5c58fac4";
        let slug = format!("java-developer-warszawa,oferta,{id}");
        let html = fixture(
            json!([{
                "id":id,"offerUrlName":slug,"title":"Senior Java Developer","employer":"Acme",
                "workplace":[{"city":"Warszawa"},{"city":"Warszawa"}],
                "positionLevels":[{"value":"senior"}],"technologies":["Java","Spring"],
                "workModes":["hybrydowa","zdalna"],
                "typesOfContracts":[{"id":0,"salary":null},{"id":3,"salary":{
                    "from":120,"to":160,"currencySymbol":"zł","timeUnitId":1
                }}]
            }]),
            2,
            3,
        );
        let page = parse(&html, &search_url("java", true, 2).unwrap(), 2).unwrap();
        assert!(page.has_more);
        assert_eq!(page.listings.len(), 1);
        let p = &page.listings[0];
        assert_eq!(p.external_id, id);
        assert_eq!(p.slug, slug);
        assert_eq!(p.work_mode, Some(WorkMode::Remote));
        assert_eq!(p.cities, ["Warszawa"]);
        assert_eq!(p.skills, ["Java", "Spring"]);
        let salary = p.salary.as_ref().unwrap();
        assert_eq!(salary.currency, "PLN");
        assert_eq!(salary.period, PayPeriod::Hour);
        assert_eq!(salary.contract, Contract::B2b);
        assert_eq!(salary.min, Some(120));
    }

    #[test]
    fn protocol_empty_searches_end_and_unexpected_pages_fail() {
        let url = search_url("zzxxnotfound", false, 1).unwrap();
        let empty = parse(&fixture(json!([]), 1, 0), &url, 1).unwrap();
        assert!(!empty.has_more);
        assert!(empty.listings.is_empty());
        assert!(parse(&fixture(json!([]), 1, 4), &url, 2).is_err());
        assert!(parse("<html>blocked</html>", &url, 1).is_err());
        assert!(parse(&fixture(json!([{"title":"bad"}]), 1, 4), &url, 1).is_err());
    }

    #[test]
    fn protocol_search_encodes_keywords_and_uses_the_remote_public_path() {
        let url = search_url(" C# & C++ ", true, 2).unwrap();
        assert_eq!(url.path(), "/filtry/zdalna;rw");
        assert_eq!(
            url.query_pairs().collect::<Vec<_>>(),
            [
                ("kw".into(), "C# & C++".into()),
                ("pageNumber".into(), "2".into())
            ]
        );
        assert_eq!(
            search_url("", false, 1).unwrap().as_str(),
            "https://theprotocol.it/praca"
        );
    }
}

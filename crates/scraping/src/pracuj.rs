use super::*;

pub(super) fn search_url(keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    let mut url = Url::parse("https://www.pracuj.pl/praca").unwrap();
    // Public search paths are lowercase. Reserved delimiters are represented
    // by their decimal codes, e.g. UI/UX becomes ui-x47-ux.
    let keyword = keyword
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if !keyword.is_empty() {
        let term = keyword
            .replace(", ", ",")
            .replace(',', "-x44-")
            .replace('/', "-x47-")
            .replace(';', "-x59-")
            .replace('&', "-x38-")
            .replace('?', "-x63-")
            .replace(':', "-x58-");
        url.path_segments_mut()
            .map_err(|_| INVALID)?
            .push(&format!("{term};kw"));
        if term.contains('+') {
            url.set_path(&url.path().replace('+', "%2B"));
        }
    }
    if remote {
        url.path_segments_mut()
            .map_err(|_| INVALID)?
            .push("praca zdalna;wm,home-office");
    }
    url.query_pairs_mut().append_pair("cc", "5015,5016");
    if page > 1 {
        url.query_pairs_mut().append_pair("pn", &page.to_string());
    }
    Ok(url)
}

pub(super) fn parse(html: &str, _url: &Url, page: u32) -> Result<PositionPage, &'static str> {
    let doc = Document::from(html);
    let state = next_data(&doc)?;
    let props = &state["props"]["pageProps"];
    let criteria = &props["searchCriteria"];
    if criteria["pn"].as_u64() != Some(u64::from(page)) {
        return Err("The board returned a different page.");
    }
    let size = criteria["rop"].as_u64().filter(|n| *n > 0).ok_or(INVALID)?;
    let data = props["dehydratedState"]["queries"]
        .as_array()
        .ok_or(INVALID)?
        .iter()
        .find(|q| q["queryKey"][0] == "jobOffers")
        .map(|q| &q["state"]["data"])
        .ok_or(INVALID)?;
    let rows = data["groupedOffers"].as_array().ok_or(INVALID)?;
    let total = data["groupedOffersTotalCount"].as_u64().ok_or(INVALID)?;
    let mut listings = Vec::new();
    for row in rows {
        let offers = row["offers"].as_array().ok_or(INVALID)?;
        let mut postings: Vec<_> = offers
            .iter()
            .filter_map(|offer| posting(row, offer))
            .collect();
        postings.sort_by_key(|p| p.external_id.parse::<u64>().unwrap_or(u64::MAX));
        if !postings.is_empty() {
            let cities: std::collections::BTreeSet<_> = postings
                .iter()
                .flat_map(|p| p.cities.iter().cloned())
                .collect();
            let mut first = postings.remove(0);
            first.cities = cities.into_iter().collect();
            listings.push(first);
        }
    }
    checked_page(
        listings,
        rows.len(),
        u64::from(page).saturating_mul(size) < total,
    )
}

fn posting(row: &Value, offer: &Value) -> Option<Position> {
    let uri = Url::parse(offer["offerAbsoluteUri"].as_str()?).ok()?;
    if uri.scheme() != "https" || uri.host_str() != Some("www.pracuj.pl") {
        return None;
    }
    let slug = uri.path().strip_prefix("/praca/")?;
    let (_, external_id) = slug.rsplit_once(",oferta,")?;
    if external_id.is_empty() || !external_id.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if offer["partitionId"].as_u64()?.to_string() != external_id {
        return None;
    }
    let mut position = position(
        JobBoard::Pracuj,
        &row["jobTitle"],
        &row["companyName"],
        &Value::String(slug.into()),
        &Value::String(external_id.into()),
    )?;
    let modes = strings(&row["workModes"]);
    position.work_mode = if modes.iter().any(|m| m.to_lowercase().contains("zdalna")) {
        Some(WorkMode::Remote)
    } else if modes.iter().any(|m| m.to_lowercase().contains("hybrydowa")) {
        Some(WorkMode::Hybrid)
    } else if modes
        .iter()
        .any(|m| m.to_lowercase().contains("stacjonarna"))
    {
        Some(WorkMode::Onsite)
    } else {
        None
    };
    if offer["isWholePoland"] != true
        && let Some(city) = offer["displayWorkplace"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
    {
        position.cities.push(city.split(',').next()?.trim().into());
    }
    position.seniority = strings(&row["positionLevels"])
        .iter()
        .filter_map(|s| {
            let s = s.to_lowercase();
            if s.contains("junior") {
                Some("Junior")
            } else if s.contains("senior") {
                Some("Senior")
            } else if s.contains("mid") || s.contains("regular") {
                Some("Mid")
            } else if s.contains("ekspert") {
                Some("Expert")
            } else if s.contains("praktykant") || s.contains("stażyst") {
                Some("Trainee")
            } else if s.contains("kierownik") || s.contains("menedżer") || s.contains("dyrektor") {
                Some("Manager")
            } else {
                None
            }
        })
        .map(str::to_owned)
        .collect();
    position.expires_at = row["expirationDate"].as_str().map(str::to_owned);
    position.salary = pay(row);
    Some(position)
}

fn pay(row: &Value) -> Option<SalaryRange> {
    let contracts = strings(&row["typesOfContract"]);
    // A displayed range can combine gross employment and net B2B amounts.
    if contracts.len() != 1 {
        return None;
    }
    let contract = match contracts[0].to_lowercase().as_str() {
        "kontrakt b2b" => Contract::B2b,
        "umowa o pracę" => Contract::Employment,
        "umowa zlecenie" => Contract::Mandate,
        _ => Contract::Other,
    };
    let text = row["salaryDisplayText"].as_str()?;
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let currency = if compact.contains("zł") {
        "PLN"
    } else if compact.contains("EUR") || compact.contains('€') {
        "EUR"
    } else if compact.contains("USD") || compact.contains('$') {
        "USD"
    } else {
        return None;
    };
    let period = if compact.contains("/mies.") {
        PayPeriod::Month
    } else if compact.contains("/godz.") {
        PayPeriod::Hour
    } else if compact.contains("/dzień") || compact.contains("/dziennie") {
        PayPeriod::Day
    } else {
        return None;
    };
    let prefix: String = compact
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | '–' | '-'))
        .collect();
    let amounts: Vec<_> = prefix
        .split(['–', '-'])
        .map(|s| s.replace(',', ".").parse::<f64>().ok())
        .collect();
    let amount = |n: Option<f64>| {
        n.filter(|n| *n > 0. && *n <= u32::MAX as f64)
            .map(|n| n.round() as u32)
    };
    let min = amount(*amounts.first()?);
    let max = amount(if amounts.len() == 1 {
        amounts[0]
    } else {
        amounts[1]
    });
    if min.is_none() && max.is_none() {
        return None;
    }
    Some(SalaryRange {
        contract,
        min,
        max,
        currency: currency.into(),
        period,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let state = serde_json::json!({"props":{"pageProps":{
            "searchCriteria":{"pn":2,"rop":1},
            "dehydratedState":{"queries":[{"queryKey":["jobOffers"],"state":{"data":{
                "groupedOffersTotalCount":3,
                "groupedOffers":[{"jobTitle":"Senior Java Developer","companyName":"Acme",
                    "expirationDate":"2027-01-01T22:59:59Z","salaryDisplayText":"100–135 zł netto (+ VAT) / godz.",
                    "typesOfContract":["Kontrakt B2B"],"positionLevels":["Starszy specjalista (senior)"],
                    "workModes":["Praca zdalna"],"offers":[
                        {"partitionId":123,"offerAbsoluteUri":"https://www.pracuj.pl/praca/java-warszawa,oferta,123","displayWorkplace":"Warszawa, Wola"},
                        {"partitionId":124,"offerAbsoluteUri":"https://www.pracuj.pl/praca/java-krakow,oferta,124","displayWorkplace":"Kraków"}
                    ]}]
            }}}]}
        }}});
        format!("<script id=\"__NEXT_DATA__\">{state}</script>")
    }

    #[test]
    fn public_page_preserves_posting_id_locations_and_available_metadata() {
        let page = parse(&fixture(), &search_url("java", true, 2).unwrap(), 2).unwrap();
        assert_eq!(page.listings.len(), 1);
        assert!(page.has_more);
        assert_eq!(page.listings[0].external_id, "123");
        assert_eq!(page.listings[0].cities, ["Kraków", "Warszawa"]);
        assert_eq!(page.listings[0].work_mode, Some(WorkMode::Remote));
        assert_eq!(page.listings[0].seniority, ["Senior"]);
        assert_eq!(page.listings[0].salary.as_ref().unwrap().min, Some(100));
        assert_eq!(
            page.listings[0].salary.as_ref().unwrap().period,
            PayPeriod::Hour
        );
        assert_eq!(
            page.listings[0].expires_at.as_deref(),
            Some("2027-01-01T22:59:59Z")
        );
    }

    #[test]
    fn group_representative_is_stable_when_source_order_changes() {
        let html = fixture().replace("123", "999");
        let page = parse(&html, &search_url("java", true, 2).unwrap(), 2).unwrap();
        assert_eq!(page.listings.len(), 1);
        assert_eq!(page.listings[0].external_id, "124");
        assert_eq!(page.listings[0].slug, "java-krakow,oferta,124");
        assert_eq!(page.listings[0].cities, ["Kraków", "Warszawa"]);
    }

    #[test]
    fn canonical_search_preserves_it_scope_keyword_remote_and_page() {
        assert_eq!(
            search_url(" UI/UX ", false, 1).unwrap().path(),
            "/praca/ui-x47-ux;kw"
        );
        assert_eq!(
            search_url("React", false, 1).unwrap().path(),
            "/praca/react;kw"
        );
        let url = search_url("C++ developer", true, 2).unwrap();
        assert!(
            url.path()
                .contains("c%2B%2B%20developer;kw/praca%20zdalna;wm,home-office")
        );
        assert!(
            url.query_pairs()
                .any(|(k, v)| k == "cc" && v == "5015,5016")
        );
        assert!(url.query_pairs().any(|(k, v)| k == "pn" && v == "2"));
        assert!(
            !search_url("", false, 1)
                .unwrap()
                .query_pairs()
                .any(|(k, _)| k == "pn")
        );
    }

    #[test]
    fn malformed_wrong_page_and_empty_results_are_distinct() {
        let url = search_url("", false, 1).unwrap();
        assert!(parse("broken", &url, 1).is_err());
        assert!(parse(&fixture(), &url, 1).is_err());
        let html = r#"<script id="__NEXT_DATA__">{"props":{"pageProps":{"searchCriteria":{"pn":1,"rop":50},"dehydratedState":{"queries":[{"queryKey":["jobOffers"],"state":{"data":{"groupedOffers":[],"groupedOffersTotalCount":0}}}]}}}}</script>"#;
        let page = parse(html, &url, 1).unwrap();
        assert!(page.listings.is_empty());
        assert!(!page.has_more);
    }

    #[test]
    fn combined_contract_ranges_are_not_mislabeled_as_one_contract() {
        assert!(pay(&serde_json::json!({"salaryDisplayText":"16 500–21 168 zł / mies. (zal. od umowy)","typesOfContract":["Umowa o pracę","Kontrakt B2B"]})).is_none());
        let salary = pay(&serde_json::json!({"salaryDisplayText":"25 800 zł brutto / mies.","typesOfContract":["Umowa o pracę"]})).unwrap();
        assert_eq!(salary.min, Some(25800));
        assert_eq!(salary.max, Some(25800));
    }
}

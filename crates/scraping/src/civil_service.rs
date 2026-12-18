//! Public vacancy search used by rekrutacje.gov.pl. Only fetch open recruitment
//! summaries, never candidate data or the per-vacancy application form.
use super::{
    Contract, INVALID, JobBoard, PayPeriod, Position, PositionPage, SalaryRange, Url, Value,
    WorkMode,
};

// This host sends only its leaf certificate. Supply its missing Certum DV TLS
// G2 R39 intermediate only for this fixed origin (redirects are disabled).
// https://certumdvtlsg2r39ca.repository.certum.pl/certumdvtlsg2r39ca.cer
pub(super) fn issuer() -> Result<reqwest::Certificate, String> {
    reqwest::Certificate::from_pem(include_bytes!("certum-dv-tls-g2-r39.pem"))
        .map_err(|_| "Could not load the civil service issuer certificate.".into())
}

pub(super) fn search_url(keyword: &str, remote: bool, page: u32) -> Url {
    let mut url = Url::parse("https://rekrutacje.gov.pl/backend/api/es/recruitments").unwrap();
    let mut params = url.query_pairs_mut();
    params
        .append_pair("status[]", "possibleApplication")
        .append_pair("order[createdAt]", "desc")
        .append_pair("page", &page.to_string())
        .append_pair("itemsPerPage", "20");
    if !keyword.is_empty() {
        params.append_pair("search", keyword);
    }
    if remote {
        params.append_pair("trybPracy[]", "mozliwoscPracyZdalnej");
    }
    drop(params);
    url
}

fn salary(data: &Value) -> Option<SalaryRange> {
    let amount = |v: &Value| {
        let n = v
            .as_f64()
            .or_else(|| v.as_str()?.replace(',', ".").parse().ok())?;
        (n > 0. && n < u32::MAX as f64).then(|| n.round() as u32)
    };
    let (min, max) = match data["wynagrodzenie"].as_str()? {
        "widelkiWynagrodzenia" => (amount(&data["odBrutto"]), amount(&data["doBrutto"])),
        "okreslonaKwota" => {
            let value = amount(&data["kwotaWynagrodzeniaBrutto"])?;
            match data["przedrostekWynagrodzenia"].as_str() {
                Some("nieMniejNiz") => (Some(value), None),
                None | Some("") => (Some(value), Some(value)),
                _ => return None, // approximate pay is not an exact range
            }
        }
        _ => return None,
    };
    if min.is_none() && max.is_none() || min.zip(max).is_some_and(|(lo, hi)| lo > hi) {
        return None;
    }
    Some(SalaryRange {
        min,
        max,
        currency: "PLN".into(),
        period: PayPeriod::Month,
        contract: match data["rodzajUmowy"].as_str() {
            Some("umowaOPraceMianowanie" | "naCzasZastepstwa" | "naCzasProjektu") => {
                Contract::Employment
            }
            _ => Contract::Other,
        },
    })
}

fn parse_listing(row: &Value) -> Option<Position> {
    let field = |key: &str| row[key].as_str().map(str::trim).filter(|s| !s.is_empty());
    let data = row.get("data")?.get(0)?;
    let id = field("id")?;
    JobBoard::CivilService.posting_url(id)?;
    let city = if data["adresInnyNizUrzad"] == true {
        data["miejscowosc"].as_str()
    } else {
        field("city")
    };
    let work_mode = match data["trybPracy"].as_str() {
        Some("mozliwoscPracyZdalnej") => Some(WorkMode::Remote),
        Some("mozliwoscPracyHybrydowej") => Some(WorkMode::Hybrid),
        Some("pracaStacjonarna") => Some(WorkMode::Onsite),
        _ => None,
    };
    // A midnight timestamp identifies the final *inclusive* Polish calendar day.
    let expires_at = data["terminSkladaniaDokumentow"].as_str().and_then(|date| {
        let day = date.get(..10)?.parse::<jiff::civil::Date>().ok()?;
        let end = day
            .tomorrow()
            .ok()?
            .at(0, 0, 0, 0)
            .in_tz("Europe/Warsaw")
            .ok()?;
        Some(end.timestamp().to_string())
    });
    let mut title = field("position")?.to_owned();
    if let Some(area) = data["doSpraw"]
        .as_str()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        title.push_str(" ds. ");
        title.push_str(area);
    }
    Some(Position {
        board: JobBoard::CivilService,
        external_id: id.into(),
        slug: id.into(),
        title,
        company: field("institutionName")?.into(),
        cities: city
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(String::from)
            .into_iter()
            .collect(),
        work_mode,
        category: None,
        salary_text: None,
        salary: salary(data),
        expires_at,
        seniority: vec![],
        skills: vec![],
    })
}

pub(super) fn parse(text: &str) -> Result<PositionPage, &'static str> {
    let value: Value = serde_json::from_str(text).map_err(|_| INVALID)?;
    let rows = value["hydra:member"].as_array().ok_or(INVALID)?;
    let mut listings = Vec::new();
    for row in rows {
        if row["status"].as_str().ok_or(INVALID)? == "possibleApplication" {
            listings.push(parse_listing(row).ok_or(INVALID)?);
        }
    }
    Ok(PositionPage {
        listings,
        has_more: value["hydra:view"]["hydra:next"].is_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn public_vacancies_are_filtered_and_paginated() {
        let url = search_url("C++ & Rust", true, 2);
        assert!(url.as_str().contains("search=C%2B%2B+%26+Rust"));
        assert!(url.as_str().contains("page=2"));
        assert!(url.as_str().contains("status%5B%5D=possibleApplication"));
        assert!(
            url.as_str()
                .contains("trybPracy%5B%5D=mozliwoscPracyZdalnej")
        );
        let id = "01a282e6-eff0-786a-94e7-1cf39ca042d9";
        let result = parse(&json!({"hydra:member":[{"status":"closed"},{
            "id":id,"status":"possibleApplication","institutionName":"Urząd","position":"informatyk","city":"Gdańsk",
            "data":[{"adresInnyNizUrzad":true,"miejscowosc":"Łódź","doSpraw":"sieci",
            "trybPracy":"pracaStacjonarna","trybProwadzeniaNaboru":"zdalny",
            "wynagrodzenie":"widelkiWynagrodzenia","odBrutto":"8244,03","doBrutto":"8528,85",
            "rodzajUmowy":"umowaOPraceMianowanie","terminSkladaniaDokumentow":"2026-12-23T00:00:00+01:00"}]
        }],"hydra:view":{"hydra:next":"next"}}).to_string()).unwrap();
        assert!(result.has_more);
        assert_eq!(result.listings.len(), 1);
        let job = &result.listings[0];
        assert_eq!(job.title, "informatyk ds. sieci");
        assert_eq!(job.cities, ["Łódź"]);
        assert_eq!(job.work_mode, Some(WorkMode::Onsite));
        assert_eq!(job.expires_at.as_deref(), Some("2026-12-23T23:00:00Z"));
        assert_eq!(job.salary.as_ref().unwrap().max, Some(8529));
        assert_eq!(
            job.board.posting_url(id).unwrap(),
            format!("https://rekrutacje.gov.pl/kandydat/szczegoly-ogloszenia/{id}")
        );
        assert!(job.board.posting_url("../escape").is_none());
        assert!(!parse(r#"{"hydra:member":[]}"#).unwrap().has_more);
        assert!(parse("{}").is_err());
    }
}

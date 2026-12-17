//! Read only the public search pages, one request per board and page. No browser
//! cookies, private API calls, JavaScript execution or per-listing requests.
use std::time::Duration;

use dejapply_core::{Contract, JobBoard, PayPeriod, Position, PositionPage, SalaryRange, WorkMode};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::Value;

const INVALID: &str = "Could not read the board’s listings. Its page format may have changed.";
const MAX_BYTES: usize = 6 * 1024 * 1024;

fn search_url(board: JobBoard, keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    let keyword = keyword.trim();
    if keyword.chars().count() > 120 || !(1..=200).contains(&page) {
        return Err("Invalid search or page number.".into());
    }
    let mut url = match board {
        JobBoard::NoFluffJobs => {
            let mut url = Url::parse("https://nofluffjobs.com/pl").unwrap();
            let mut criteria = Vec::new();
            if !keyword.is_empty() {
                criteria.push(format!("keyword={keyword}"));
            }
            if remote {
                criteria.push("city=remote".into());
            }
            // Without explicit criteria the landing page ignores pagination.
            if criteria.is_empty() {
                criteria.push("seniority=trainee,junior,mid,senior,expert".into());
            }
            url.query_pairs_mut()
                .append_pair("criteria", &criteria.join(" "));
            url
        }
        JobBoard::JustJoinIt => {
            let location = if remote { "remote" } else { "all-locations" };
            let mut url =
                Url::parse(&format!("https://justjoin.it/job-offers/{location}")).unwrap();
            if !keyword.is_empty() {
                url.query_pairs_mut().append_pair("keyword", keyword);
            }
            url
        }
    };
    if page > 1 {
        url.query_pairs_mut().append_pair("page", &page.to_string());
    }
    Ok(url)
}

pub async fn search(
    board: JobBoard,
    keyword: &str,
    remote: bool,
    page: u32,
) -> Result<PositionPage, String> {
    let url = search_url(board, keyword, remote, page)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(18))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("DejaApply/0.1 (desktop job search)")
        .build()
        .map_err(|_| "Could not start the search.")?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| "Could not reach the board.")?;
    if !response.status().is_success() {
        return Err(format!("The board returned {}.", response.status()));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Download interrupted.")?
    {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err("The search page was too large.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let html = std::str::from_utf8(&bytes).map_err(|_| INVALID)?;
    let mut result = match board {
        JobBoard::NoFluffJobs => no_fluff_jobs(html, page)?,
        JobBoard::JustJoinIt => just_join_it(html)?,
    };
    if remote {
        result
            .listings
            .retain(|p| p.work_mode == Some(WorkMode::Remote));
    }
    Ok(result)
}

fn no_fluff_jobs(html: &str, page: u32) -> Result<PositionPage, &'static str> {
    let (_, state) = html.split_once(r#"id="serverApp-state""#).ok_or(INVALID)?;
    let (_, state) = state.split_once('>').ok_or(INVALID)?;
    let (state, _) = state.split_once("</script>").ok_or(INVALID)?;
    let state: Value = serde_json::from_str(state).map_err(|_| INVALID)?;
    let search = state
        .as_object()
        .and_then(|map| map.values().find(|v| v["postings"].is_array()))
        .ok_or(INVALID)?;
    // The server sends cumulative results up to page five. Later pages may
    // include unrelated recommendations, which aren't exact search matches.
    let pages = search["exactMatchesPages"].as_u64().ok_or(INVALID)?.min(5);
    let rows = search["postings"].as_array().ok_or(INVALID)?;
    let listings = rows
        .iter()
        .filter_map(|row| {
            let location = &row["location"];
            let skills = row["tiles"]["values"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|t| t["type"] == "requirement")
                .filter_map(|t| t["value"].as_str().map(str::to_owned))
                .collect();
            let salary = &row["salary"];
            position(
                JobBoard::NoFluffJobs,
                row,
                &row["name"],
                &row["url"],
                &row["reference"],
            )
            .map(|mut p| {
                p.work_mode = work_mode(&location["type"]);
                p.cities = cities(&location["places"]);
                p.seniority = strings(&row["seniority"]);
                p.skills = skills;
                if salary["disclosedAt"] == "VISIBLE" {
                    p.salary = salary_range(salary, "period");
                }
                p
            })
        })
        .collect();
    checked_page(listings, rows.len(), u64::from(page) < pages)
}

fn just_join_it(html: &str) -> Result<PositionPage, &'static str> {
    // Next.js embeds the serialized offer list in one or more JSON string
    // chunks. Decode the chunks as data, then read just the offers array.
    let mut data = String::new();
    for script in html.split("self.__next_f.push(").skip(1) {
        if let Some((payload, _)) = script.split_once(")</script>")
            && let Ok((1, text)) = serde_json::from_str::<(u8, String)>(payload)
        {
            data.push_str(&text);
        }
    }
    let Some((_, offers)) = data.split_once(r#""offers":["#) else {
        if html.contains(r#""numberOfItems":0,"itemListElement":[]"#) {
            return checked_page(vec![], 0, false);
        }
        return Err(INVALID);
    };
    let offers = format!("[{offers}");
    let rows = Vec::<Value>::deserialize(&mut serde_json::Deserializer::from_str(&offers))
        .map_err(|_| INVALID)?;
    let listings = rows
        .iter()
        .filter_map(|row| {
            position(
                JobBoard::JustJoinIt,
                row,
                &row["companyName"],
                &row["slug"],
                &row["guid"],
            )
            .map(|mut p| {
                p.work_mode = work_mode(&row["workplaceType"]);
                p.expires_at = row["expiredAt"].as_str().map(str::to_owned);
                p.cities = cities(&row["multilocation"]);
                if p.cities.is_empty()
                    && let Some(city) = row["city"].as_str()
                {
                    p.cities.push(city.into());
                }
                if let Some(level) = row["experienceLevel"].as_str() {
                    p.seniority.push(level.into());
                }
                p.skills = strings(&row["requiredSkills"]);
                p.salary = row["employmentTypes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|s| s["currencySource"] == "original")
                    .find_map(|s| salary_range(s, "unit"));
                p
            })
        })
        .collect();
    checked_page(
        listings,
        rows.len(),
        html.contains(r#"aria-label="Next" href="#),
    )
}

fn checked_page(
    listings: Vec<Position>,
    row_count: usize,
    has_more: bool,
) -> Result<PositionPage, &'static str> {
    if listings.is_empty() && row_count > 0 {
        return Err(INVALID);
    }
    Ok(PositionPage { listings, has_more })
}

fn position(
    board: JobBoard,
    row: &Value,
    company: &Value,
    slug: &Value,
    id: &Value,
) -> Option<Position> {
    let slug = slug.as_str()?;
    board.posting_url(slug)?;
    let title = row["title"].as_str()?.trim();
    let company = company.as_str()?.trim();
    if title.is_empty() || company.is_empty() {
        return None;
    }
    Some(Position {
        board,
        slug: slug.into(),
        external_id: id.as_str().filter(|s| !s.is_empty()).unwrap_or(slug).into(),
        title: title.into(),
        company: company.into(),
        cities: vec![],
        work_mode: None,
        seniority: vec![],
        skills: vec![],
        salary: None,
        expires_at: None,
    })
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

fn cities(places: &Value) -> Vec<String> {
    let mut cities = Vec::new();
    for place in places.as_array().into_iter().flatten() {
        if let Some(city) = place["city"].as_str()
            && !city.is_empty()
            && city != "Remote"
            && !cities.iter().any(|c| c == city)
        {
            cities.push(city.to_owned());
        }
    }
    cities
}

fn work_mode(value: &Value) -> Option<WorkMode> {
    match value.as_str()? {
        "remote" => Some(WorkMode::Remote),
        "hybrid" => Some(WorkMode::Hybrid),
        "onsite" | "office" => Some(WorkMode::Onsite),
        _ => None,
    }
}

fn salary_range(value: &Value, period: &str) -> Option<SalaryRange> {
    let amount = |v: &Value| {
        v.as_f64()
            .filter(|n| *n > 0. && *n <= u32::MAX as f64)
            .map(|n| n.round() as u32)
    };
    let min = amount(&value["from"]);
    let max = amount(&value["to"]);
    if min.is_none() && max.is_none() {
        return None;
    }
    Some(SalaryRange {
        min,
        max,
        currency: value["currency"].as_str()?.into(),
        contract: match value["type"].as_str()? {
            "b2b" => Contract::B2b,
            "permanent" => Contract::Employment,
            "mandate_contract" | "mandate" => Contract::Mandate,
            _ => Contract::Other,
        },
        period: match value[period].as_str()?.to_lowercase().as_str() {
            "hour" => PayPeriod::Hour,
            "day" => PayPeriod::Day,
            "month" => PayPeriod::Month,
            "year" => PayPeriod::Year,
            _ => return None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "contacts both public job boards"]
    fn live_positions() {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            for board in [JobBoard::NoFluffJobs, JobBoard::JustJoinIt] {
                for (keyword, remote, page) in [("", false, 1), ("java", true, 2)] {
                    let result = search(board, keyword, remote, page).await.unwrap();
                    println!(
                        "{board:?} {keyword} {page}: {} listings, more={}",
                        result.listings.len(),
                        result.has_more
                    );
                    assert!(!result.listings.is_empty());
                    assert!(
                        result.listings.iter().all(|p| p.board == board
                            && (!remote || p.work_mode == Some(WorkMode::Remote)))
                    );
                }
            }
        });
    }

    #[test]
    fn no_fluff_extracts_public_fields_and_stops_before_recommendations() {
        let html = r#"<script id="serverApp-state" type="application/json">
        {"random-key":{"postings":[{"reference":"abc","name":"Dev","title":"Rust","url":"rust-dev",
        "location":{"type":"hybrid","places":[{"city":"Gdańsk"},{"city":"Gdańsk"},{}]},
        "tiles":{"values":[{"type":"requirement","value":"Rust"}]},
        "salary":{"from":100,"to":150,"period":"Hour","type":"b2b","currency":"PLN","disclosedAt":"VISIBLE"}},
        {"name":"Dev","title":"Other","url":"../invalid"}],"exactMatchesPages":1,"totalPages":5}}</script>"#;
        let results = no_fluff_jobs(html, 1).unwrap();
        assert!(!results.has_more);
        assert_eq!(results.listings.len(), 1);
        let job = &results.listings[0];
        assert_eq!(job.skills, ["Rust"]);
        assert_eq!(job.cities, ["Gdańsk"]);
        assert_eq!(job.salary.as_ref().unwrap().period, PayPeriod::Hour);
    }

    #[test]
    fn just_join_decodes_chunks_and_uses_original_currency() {
        let html = r#"<script>self.__next_f.push([1,"{\"offers\":[{\"guid\":\"123\",\"companyName\":\"A & B\","])</script>
        <script>self.__next_f.push([1,"\"title\":\"Dev\",\"slug\":\"dev\",\"workplaceType\":\"office\",\"employmentTypes\":[{\"currencySource\":\"conversion\",\"from\":999},{\"currencySource\":\"original\",\"from\":120,\"currency\":\"EUR\",\"type\":\"b2b\",\"unit\":\"hour\"}]}]}"])</script><a aria-label="Next" href="/next">"#;
        let page = just_join_it(html).unwrap();
        assert!(page.has_more);
        assert_eq!(page.listings[0].work_mode, Some(WorkMode::Onsite));
        assert_eq!(page.listings[0].salary.as_ref().unwrap().min, Some(120));
    }

    #[test]
    fn empty_results_are_distinct_from_broken_pages() {
        assert!(no_fluff_jobs("oops", 1).is_err());
        assert!(just_join_it("oops").is_err());
        assert!(
            just_join_it(r#"{"numberOfItems":0,"itemListElement":[]}"#)
                .unwrap()
                .listings
                .is_empty()
        );
        assert!(no_fluff_jobs(r#"<script id="serverApp-state">{"q":{"postings":[],"exactMatchesPages":1}}</script>"#, 1).unwrap().listings.is_empty());
    }
}

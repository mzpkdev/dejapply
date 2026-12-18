//! Read only the public search pages, one request per board and page. No browser
//! cookies, private API calls, JavaScript execution or per-listing requests.
mod bulldog;
mod civil_service;
mod coi;
mod pracuj;
mod protocol;
mod solid;

use std::collections::HashSet;
use std::time::Duration;

use dejapply_core::{Contract, JobBoard, PayPeriod, Position, PositionPage, SalaryRange, WorkMode};
use dom_query::Document;
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::Value;

const INVALID: &str = "Could not read the board’s listings. Its page format may have changed.";
const MAX_BYTES: usize = 6 * 1024 * 1024;

pub const DEFAULT_PAGES: u32 = 3;
pub const MAX_PAGES: u32 = 10;

pub fn last_page(board: JobBoard) -> u32 {
    match board {
        // Public HTML clamps later requests to the first 100 results.
        JobBoard::NoFluffJobs => 5,
        JobBoard::Manual => 0,
        JobBoard::CivilService => 200,
        JobBoard::SolidJobs | JobBoard::Coi => 1,
        JobBoard::JustJoinIt | JobBoard::Bulldogjob | JobBoard::TheProtocol | JobBoard::Pracuj => {
            200
        }
    }
}

fn search_url(board: JobBoard, keyword: &str, remote: bool, page: u32) -> Result<Url, String> {
    let keyword = keyword.trim();
    if keyword.chars().count() > 120 || !(1..=last_page(board)).contains(&page) {
        return Err("Invalid search or page number.".into());
    }
    let mut url = match board {
        JobBoard::Coi => Url::parse("https://www.coi.gov.pl/oferty-pracy").unwrap(),
        JobBoard::CivilService => return Ok(civil_service::search_url(keyword, remote, page)),
        JobBoard::Manual => return Err("Manual positions cannot be refreshed.".into()),
        JobBoard::Bulldogjob => return bulldog::search_url(keyword, remote, page),
        JobBoard::Pracuj => return pracuj::search_url(keyword, remote, page),
        JobBoard::TheProtocol => return protocol::search_url(keyword, remote, page),
        JobBoard::SolidJobs => return solid::search_url(keyword, remote, page),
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

/// Commit one page at a time, so a failed request never rolls back earlier pages.
pub async fn crawl(
    board: JobBoard,
    keyword: &str,
    remote: bool,
    start: u32,
    max_pages: u32,
    save: impl FnMut(u32, PositionPage) -> Result<(), String>,
) -> Result<(), String> {
    let mut builder = Client::builder();
    if board == JobBoard::CivilService {
        builder = builder.tls_certs_merge([civil_service::issuer()?]);
    }
    let client = builder
        .timeout(Duration::from_secs(18))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("DejaApply/0.1 (desktop job search)")
        .build()
        .map_err(|_| "Could not start the search.")?;
    let client = &client;
    walk(
        start,
        max_pages,
        remote,
        |page| async move {
            let url = search_url(board, keyword, remote, page)?;
            let mut result = fetch(client, board, url, page, keyword).await?;
            result.has_more &= page < last_page(board);
            Ok(result)
        },
        save,
    )
    .await
}

async fn walk<F: Future<Output = Result<PositionPage, String>> + Send>(
    start: u32,
    max_pages: u32,
    remote: bool,
    mut fetch_page: impl FnMut(u32) -> F,
    mut save: impl FnMut(u32, PositionPage) -> Result<(), String>,
) -> Result<(), String> {
    if !(1..=MAX_PAGES).contains(&max_pages) {
        return Err(format!("Choose between 1 and {MAX_PAGES} pages."));
    }
    let mut ids = HashSet::new();
    let mut slugs = HashSet::new();
    for offset in 0..max_pages {
        let number = start + offset;
        let mut page = fetch_page(number)
            .await
            .map_err(|e| format!("Page {number} · {e}"))?;
        page.listings
            .retain(|p| ids.insert(p.external_id.clone()) && slugs.insert(p.slug.clone()));
        // Stop on a repeated window, but not when the local remote filter alone hid all results.
        page.has_more &= !page.listings.is_empty();
        if remote {
            page.listings
                .retain(|p| p.work_mode == Some(WorkMode::Remote));
        }
        let more = page.has_more;
        save(number, page).map_err(|e| format!("Page {number} · {e}"))?;
        if !more {
            break;
        }
    }
    Ok(())
}

async fn fetch(
    client: &Client,
    board: JobBoard,
    url: Url,
    page: u32,
    keyword: &str,
) -> Result<PositionPage, String> {
    let mut response = client
        .get(url.clone())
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
    match board {
        JobBoard::Coi => coi::parse(html, keyword),
        JobBoard::CivilService => civil_service::parse(html),
        JobBoard::Manual => Err("Manual positions cannot be refreshed."),
        JobBoard::NoFluffJobs => no_fluff_jobs(html, page),
        JobBoard::JustJoinIt => just_join_it(html, &url, page),
        JobBoard::Bulldogjob => bulldog::parse(html, &url, page),
        JobBoard::Pracuj => pracuj::parse(html, &url, page),
        JobBoard::TheProtocol => protocol::parse(html, &url, page),
        JobBoard::SolidJobs => solid::parse(html, &url, page),
    }
    .map_err(str::to_owned)
}

fn no_fluff_jobs(html: &str, page: u32) -> Result<PositionPage, &'static str> {
    let doc = Document::from(html);
    let state = doc.select("script#serverApp-state").text();
    let state: Value = serde_json::from_str(&state).map_err(|_| INVALID)?;
    let search = state
        .as_object()
        .and_then(|map| map.values().find(|v| v["postings"].is_array()))
        .ok_or(INVALID)?;
    // Load more appends to the previous pages. Ignore the earlier prefix, including
    // when a new batch starts partway through a search. Recommendations are separate.
    let pages = search["exactMatchesPages"].as_u64().ok_or(INVALID)?;
    let params = &search["params"];
    if let Some(actual) = params["page"].as_u64()
        && actual != u64::from(page)
    {
        return Err("The board returned a different page.");
    }
    let rows = search["postings"].as_array().ok_or(INVALID)?;
    let offset = if page > 1 {
        let size = params["pageSize"]
            .as_u64()
            .filter(|s| *s > 0)
            .ok_or(INVALID)?;
        usize::try_from(size.checked_mul(u64::from(page - 1)).ok_or(INVALID)?)
            .map_err(|_| INVALID)?
    } else {
        0
    };
    let rows = rows.get(offset..).unwrap_or_default();
    let more = page < last_page(JobBoard::NoFluffJobs)
        && u64::from(page) < pages
        && doc
            .select(r#"button[nfjloadmore]:not([disabled]):not([aria-disabled="true"])"#)
            .exists();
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
                &row["title"],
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
    checked_page(listings, rows.len(), more)
}

// Only use a forward link as a signal. Rebuild the request from the original
// board, keyword and location so page markup cannot redirect the scraper.
fn just_join_more(html: &str, url: &Url, page: u32) -> bool {
    if page >= last_page(JobBoard::JustJoinIt) {
        return false;
    }
    let doc = Document::from(html);
    let next = (page + 1).to_string();
    let selector = format!(
        r#"a[aria-label="Next" i], a[rel~="next"], link[rel~="next"], a[aria-label="Page {next}"]"#
    );
    doc.select(&selector).nodes().iter().any(|link| {
        !link.has_attr("disabled")
            && link.attr("aria-disabled").as_deref() != Some("true")
            && link
                .attr("href")
                .and_then(|href| url.join(&href).ok())
                .is_some_and(|target| {
                    target.origin() == url.origin()
                        && target.path() == url.path()
                        && target
                            .query_pairs()
                            .any(|(key, value)| key == "page" && value == next)
                })
    })
}

fn next_chunks(html: &str) -> String {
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
    data
}

fn just_join_it(html: &str, url: &Url, page: u32) -> Result<PositionPage, &'static str> {
    let data = next_chunks(html);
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
                &row["title"],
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
    checked_page(listings, rows.len(), just_join_more(html, url, page))
}

fn next_data(doc: &Document) -> Result<Value, &'static str> {
    serde_json::from_str(&doc.select("script#__NEXT_DATA__").text()).map_err(|_| INVALID)
}

fn checked_page(
    listings: Vec<Position>,
    row_count: usize,
    has_more: bool,
) -> Result<PositionPage, &'static str> {
    if listings.is_empty() && row_count > 0 {
        return Err(INVALID);
    }
    Ok(PositionPage {
        listings,
        has_more: row_count > 0 && has_more,
    })
}

fn position(
    board: JobBoard,
    title: &Value,
    company: &Value,
    slug: &Value,
    id: &Value,
) -> Option<Position> {
    let slug = slug.as_str()?;
    board.posting_url(slug)?;
    let title = title.as_str()?.trim();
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
        category: None,
        salary_text: None,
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

    #[tokio::test]
    #[ignore = "contacts public job boards"]
    async fn live_positions() {
        for &board in JobBoard::ALL.iter().filter(|&&b| last_page(b) > 0) {
            let mut seen = HashSet::new();
            let mut pages = Vec::new();
            let public_sector = matches!(board, JobBoard::CivilService | JobBoard::Coi);
            crawl(
                board,
                if public_sector { "" } else { "java" },
                !public_sector,
                1,
                2,
                |number, page| {
                    println!(
                        "{board:?} page {number}: {} listings, more={}",
                        page.listings.len(),
                        page.has_more
                    );
                    assert!(!page.listings.is_empty());
                    for p in page.listings {
                        assert_eq!(p.board, board);
                        if !public_sector {
                            assert_eq!(p.work_mode, Some(WorkMode::Remote));
                        }
                        assert!(seen.insert(p.external_id));
                    }
                    pages.push(number);
                    Ok(())
                },
            )
            .await
            .unwrap();
            assert_eq!(pages.first(), Some(&1));
            if matches!(
                board,
                JobBoard::NoFluffJobs
                    | JobBoard::JustJoinIt
                    | JobBoard::Pracuj
                    | JobBoard::TheProtocol
            ) {
                assert_eq!(pages, [1, 2]);
            }
        }
    }

    fn load_more() -> &'static str {
        r#"<button type="button" nfjloadmore="">Pokaż kolejne oferty</button>
        <script id="serverApp-state">
        {"q":{"postings":[{"url":"one","title":"Dev","name":"A"},
        {"url":"two","title":"Dev","name":"B"}],
        "params":{"pageSize":1,"page":2},"exactMatchesPages":3,"totalPages":8}}</script>"#
    }

    #[test]
    fn load_more_only_yields_the_new_window_and_obeys_the_exact_match_limit() {
        let html = load_more();
        let page = no_fluff_jobs(html, 2).unwrap();
        assert_eq!(page.listings.len(), 1);
        assert_eq!(page.listings[0].slug, "two");
        assert!(page.has_more);
        for end in [
            html.replace("nfjloadmore", "disabled nfjloadmore"),
            html.replace("nfjloadmore", "unrelated"),
            html.replace("Pages\":3", "Pages\":2"),
        ] {
            assert!(!no_fluff_jobs(&end, 2).unwrap().has_more);
        }
        assert!(no_fluff_jobs(html, 3).is_err());
        assert!(search_url(JobBoard::NoFluffJobs, "", false, 6).is_err());
    }

    #[test]
    fn next_links_must_be_enabled_and_point_to_the_following_results_page() {
        let url = jj_url();
        for html in [
            r#"<a href="?keyword=java&amp;page=2" aria-label="Next">"#,
            r#"<link href="?page=2" rel="next">"#,
            r#"<a aria-label="Page 2" href="/job-offers/all-locations?page=2">"#,
        ] {
            assert!(just_join_more(html, &url, 1));
        }
        for html in [
            r#"<a aria-label="Next" href="?page=1">"#,
            r#"<a aria-label="Next" href="?page=3">"#,
            r#"<a aria-label="Next" aria-disabled="true" href="?page=2">"#,
            r#"<a rel="next" href="https://elsewhere.test/job-offers/all-locations?page=2">"#,
            r#"<a rel="next" href="/other?page=2">"#,
            r#"<script>const text = '<a aria-label="Next" href="?page=2">'</script>"#,
        ] {
            assert!(!just_join_more(html, &url, 1));
        }
        assert!(!just_join_more(
            r#"<a rel="next" href="?page=201">"#,
            &url,
            200
        ));
    }

    #[tokio::test]
    async fn walk_stops_on_repeats_and_respects_limits_before_the_remote_filter() {
        for (limit, expected) in [
            (1, vec![(2, 0, true)]),
            (4, vec![(2, 0, true), (3, 0, false)]),
        ] {
            let mut pages = Vec::new();
            walk(
                2,
                limit,
                true,
                |_| async { Ok(no_fluff_jobs(load_more(), 2).unwrap()) },
                |number, page| {
                    pages.push((number, page.listings.len(), page.has_more));
                    Ok(())
                },
            )
            .await
            .unwrap();
            assert_eq!(pages, expected);
        }
    }

    #[tokio::test]
    async fn later_failures_preserve_completed_pages_and_stop_the_batch() {
        let mut saved = Vec::new();
        let error = walk(
            1,
            3,
            false,
            |number| async move {
                if number == 1 {
                    Ok(no_fluff_jobs(load_more(), 2).unwrap())
                } else {
                    Err("offline".to_owned())
                }
            },
            |number, _| {
                saved.push(number);
                Ok(())
            },
        )
        .await
        .unwrap_err();
        assert_eq!(saved, [1]);
        assert!(error.contains("Page 2"));
        assert!(error.contains("offline"));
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

    fn jj_url() -> Url {
        search_url(JobBoard::JustJoinIt, "java", false, 1).unwrap()
    }

    #[test]
    fn just_join_decodes_chunks_and_uses_original_currency() {
        let html = r#"<script>self.__next_f.push([1,"{\"offers\":[{\"guid\":\"123\",\"companyName\":\"A & B\","])</script>
        <script>self.__next_f.push([1,"\"title\":\"Dev\",\"slug\":\"dev\",\"workplaceType\":\"office\",\"employmentTypes\":[{\"currencySource\":\"conversion\",\"from\":999},{\"currencySource\":\"original\",\"from\":120,\"currency\":\"EUR\",\"type\":\"b2b\",\"unit\":\"hour\"}]}]}"])</script><a aria-label="Next" href="?page=2">"#;
        let page = just_join_it(html, &jj_url(), 1).unwrap();
        assert!(page.has_more);
        assert_eq!(page.listings[0].work_mode, Some(WorkMode::Onsite));
        assert_eq!(page.listings[0].salary.as_ref().unwrap().min, Some(120));
    }

    #[test]
    fn empty_results_are_distinct_from_broken_pages() {
        assert!(no_fluff_jobs("oops", 1).is_err());
        assert!(just_join_it("oops", &jj_url(), 1).is_err());
        assert!(
            just_join_it(r#"{"numberOfItems":0,"itemListElement":[]}"#, &jj_url(), 1)
                .unwrap()
                .listings
                .is_empty()
        );
        assert!(no_fluff_jobs(r#"<script id="serverApp-state">{"q":{"postings":[],"exactMatchesPages":1}}</script>"#, 1).unwrap().listings.is_empty());
    }
}

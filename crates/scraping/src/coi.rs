//! COI sends the full collection in the public Next.js page. "Więcej ofert"
//! reveals more of that collection locally. Do not follow application links.
use super::{Document, INVALID, JobBoard, PositionPage, Value, WorkMode, next_chunks, position};
use dejapply_core::normalize::fold;
use serde::Deserialize;

const EMPLOYER: &str = "Centralny Ośrodek Informatyki";

pub(super) fn parse(html: &str, keyword: &str) -> Result<PositionPage, &'static str> {
    let chunks = next_chunks(html);
    let (_, count) = chunks.split_once(r#""numberOfOffers":"#).ok_or(INVALID)?;
    let total =
        usize::deserialize(&mut serde_json::Deserializer::from_str(count)).map_err(|_| INVALID)?;
    if total == 0 {
        return Ok(PositionPage {
            listings: vec![],
            has_more: false,
        });
    }
    // Reject a truncated list instead of silently importing just the visible cards.
    let rows = chunks
        .split(r#""items":"#)
        .skip(1)
        .filter_map(|s| Vec::<Value>::deserialize(&mut serde_json::Deserializer::from_str(s)).ok())
        .find(|rows| rows.len() == total && rows[0]["jobOfferId"].is_string())
        .ok_or(INVALID)?;
    let keyword = fold(keyword);
    let company = Value::String(EMPLOYER.into());
    let mut listings = Vec::new();
    for row in rows {
        let id = &row["jobOfferId"];
        if !id
            .as_str()
            .is_some_and(|s| s.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(INVALID);
        }
        let mut job = position(JobBoard::Coi, &row["title"], &company, id, id).ok_or(INVALID)?;
        let location = row["location"].as_str().unwrap_or("").trim();
        if location.eq_ignore_ascii_case("Praca zdalna") {
            job.work_mode = Some(WorkMode::Remote);
        } else if let Some((city, mode)) = location.rsplit_once(" - ") {
            job.work_mode = match mode {
                "hybrydowa" => Some(WorkMode::Hybrid),
                "zdalna" => Some(WorkMode::Remote),
                "stacjonarna" => Some(WorkMode::Onsite),
                _ => None,
            };
            job.cities.push(city.trim().into());
        } else if !location.is_empty() {
            job.cities.push(location.into());
        }
        job.category = row["category"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);
        let text = fold(&format!(
            "COI {EMPLOYER} {} {} {location}",
            job.title,
            job.category.as_deref().unwrap_or_default()
        ));
        if !keyword.split_whitespace().all(|term| text.contains(term)) {
            continue;
        }
        if let Some(html) = row["salary"].as_str() {
            let text = Document::from(html)
                .select("body")
                .text()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if text.bytes().any(|b| b.is_ascii_digit()) {
                job.salary_text = Some(text);
            }
        }
        listings.push(job);
    }
    Ok(PositionPage {
        listings,
        has_more: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(total: usize, id: &str) -> String {
        let data = json!({"numberOfOffers":total, "items":[
            {"jobOfferId":"2123","title":"Ekspert / Ekspertka","category":"Bezpieczeństwo IT",
             "location":"Warszawa - hybrydowa","salary":"<p>10 500 – 12 500 PLN brutto</p>"},
            {"jobOfferId":id,"title":"QA Engineer","location":"Praca zdalna","salary":"Do negocjacji"}
        ]}).to_string();
        let (a, b) = data.split_at(18);
        [a, b]
            .iter()
            .map(|chunk| format!("<script>self.__next_f.push({})</script>", json!([1, chunk])))
            .collect()
    }

    #[test]
    fn reads_entire_embedded_collection_and_filters_locally() {
        let html = fixture(2, "2057");
        let jobs = parse(&html, "").unwrap();
        assert!(!jobs.has_more);
        assert_eq!(jobs.listings.len(), 2);
        let job = &jobs.listings[0];
        assert_eq!(job.cities, ["Warszawa"]);
        assert_eq!(job.work_mode, Some(WorkMode::Hybrid));
        assert_eq!(
            job.salary_text.as_deref(),
            Some("10 500 – 12 500 PLN brutto")
        );
        assert!(job.salary.is_none());
        assert_eq!(
            job.board.posting_url(&job.slug).unwrap(),
            "https://www.coi.gov.pl/oferty-pracy/oferta/2123"
        );
        assert_eq!(
            parse(&html, "bezpieczenstwo warszawa")
                .unwrap()
                .listings
                .len(),
            1
        );
        let qa = parse(&html, "QA").unwrap();
        assert_eq!(qa.listings[0].work_mode, Some(WorkMode::Remote));
        assert!(qa.listings[0].salary_text.is_none());
        assert!(parse(&html, "DevOps").unwrap().listings.is_empty());
        assert!(parse(&fixture(3, "123"), "").is_err());
        assert!(parse(&fixture(2, "../42"), "").is_err());
        assert!(parse("wrong page", "").is_err());
        assert!(parse(&fixture(0, "123"), "").unwrap().listings.is_empty());
    }
}

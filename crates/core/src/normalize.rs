//! Normalized keys for matching company names, titles and posting URLs.

use std::collections::HashSet;

/// Lowercases, folds common Latin diacritics (including Polish) and turns everything that
/// isn't a letter or digit into spaces.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars().flat_map(char::to_lowercase) {
        let folded = match ch {
            'ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => "a",
            'ć' | 'č' | 'ç' => "c",
            'ę' | 'é' | 'è' | 'ê' | 'ë' | 'ě' => "e",
            'í' | 'ì' | 'î' | 'ï' => "i",
            'ł' => "l",
            'ń' | 'ñ' | 'ň' => "n",
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => "o",
            'ś' | 'š' => "s",
            'ú' | 'ù' | 'û' | 'ü' | 'ů' => "u",
            'ý' | 'ÿ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            'ř' => "r",
            'ß' => "ss",
            ch if ch.is_alphanumeric() => {
                out.push(ch);
                continue;
            }
            _ => " ",
        };
        out.push_str(folded);
    }
    out
}

fn tokens(text: &str) -> Vec<String> {
    fold(text).split_whitespace().map(str::to_owned).collect()
}

/// Legal forms and domain endings dropped from the end of company names.
const COMPANY_SUFFIXES: &[&[&str]] = &[
    &["spolka", "z", "ograniczona", "odpowiedzialnoscia"],
    &["spolka", "akcyjna"],
    &["sp", "z", "o", "o"],
    &["sp", "z", "oo"],
    &["sp", "k"],
    &["sp", "j"],
    &["s", "a"],
    &["sa"],
    &["inc"],
    &["ltd"],
    &["llc"],
    &["gmbh"],
    &["ag"],
    &["bv"],
    &["b", "v"],
    &["plc"],
    &["corp"],
    &["corporation"],
    &["limited"],
    &["co"],
    &["pl"],
    &["com"],
    &["io"],
];

/// "Allegro.pl Sp. z o.o." → "allegro".
pub fn company_key(name: &str) -> String {
    let mut words = tokens(name);
    if words.first().is_some_and(|w| w == "the") && words.len() > 1 {
        words.remove(0);
    }
    'strip: loop {
        for suffix in COMPANY_SUFFIXES {
            if words.len() > suffix.len() && words.ends_with_slice(suffix) {
                words.truncate(words.len() - suffix.len());
                continue 'strip;
            }
        }
        break;
    }
    words.join(" ")
}

trait EndsWithSlice {
    fn ends_with_slice(&self, suffix: &[&str]) -> bool;
}

impl EndsWithSlice for Vec<String> {
    fn ends_with_slice(&self, suffix: &[&str]) -> bool {
        self.len() >= suffix.len()
            && self[self.len() - suffix.len()..]
                .iter()
                .zip(suffix)
                .all(|(a, b)| a == b)
    }
}

/// True when one company key's words all appear in the other, e.g. "allegro" and
/// "allegro tech". Very short keys never count, to avoid matching on words like "it".
pub fn companies_similar(a: &str, b: &str) -> bool {
    let (shorter, longer) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if shorter.len() < 4 || shorter == longer {
        return false;
    }
    let longer: HashSet<&str> = longer.split(' ').collect();
    shorter.split(' ').all(|word| longer.contains(word))
}

fn canonical_title_word(word: &str) -> &str {
    match word {
        "engineer" | "dev" | "programmer" | "programista" | "developerka" | "programistka" => {
            "developer"
        }
        "sr" => "senior",
        "jr" => "junior",
        "regular" | "middle" => "mid",
        "fe" => "frontend",
        "be" => "backend",
        other => other,
    }
}

/// "Sr. Backend Engineer (k/m)" → "senior backend developer".
pub fn title_key(title: &str) -> String {
    tokens(title)
        .iter()
        .filter(|w| w.chars().count() > 1)
        .map(|w| canonical_title_word(w))
        .collect::<Vec<_>>()
        .join(" ")
}

const TITLE_NOISE: &[&str] = &[
    "senior",
    "junior",
    "mid",
    "lead",
    "principal",
    "staff",
    "intern",
    "and",
    "or",
    "of",
    "the",
    "for",
    "with",
    "in",
    "na",
    "do",
    "ze",
];

/// How much two title keys overlap, from 0 to 1, ignoring seniority and filler words.
/// Uses the overlap coefficient, so "backend developer" and "java backend developer" score 1.
pub fn title_similarity(a: &str, b: &str) -> f32 {
    let words = |key: &str| -> HashSet<String> {
        key.split(' ')
            .filter(|w| !w.is_empty() && !TITLE_NOISE.contains(w))
            .map(str::to_owned)
            .collect()
    };
    let (a, b) = (words(a), words(b));
    let smaller = a.len().min(b.len());
    if smaller == 0 {
        return 0.0;
    }
    a.intersection(&b).count() as f32 / smaller as f32
}

pub const SIMILAR_TITLE: f32 = 0.75;

/// Query parameters that identify a posting rather than track the visit.
const URL_ID_PARAMS: &[&str] = &[
    "currentjobid",
    "jobid",
    "job_id",
    "gh_jid",
    "jk",
    "vjk",
    "id",
];

/// Posting URL without scheme, `www.`, tracking parameters, fragment or trailing slash.
pub fn url_key(raw: &str) -> String {
    let raw = raw.trim();
    let Ok(url) = url::Url::parse(raw) else {
        return raw.to_lowercase();
    };
    let host = url.host_str().unwrap_or_default().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let path = url.path().trim_end_matches('/');
    let mut params: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (k.to_lowercase(), v.into_owned()))
        .filter(|(k, _)| URL_ID_PARAMS.contains(&k.as_str()))
        .collect();
    params.sort();
    let mut key = format!("{host}{path}");
    if !params.is_empty() {
        let query: Vec<String> = params.iter().map(|(k, v)| format!("{k}={v}")).collect();
        key.push('?');
        key.push_str(&query.join("&"));
    }
    key
}

/// A full-text query matching every word as a prefix: `back dev` → `"back"* "dev"*`.
pub fn fts_query(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn company_keys_drop_legal_forms_and_domains() {
        assert_eq!(company_key("Allegro.pl Sp. z o.o."), "allegro");
        assert_eq!(company_key("ALLEGRO sp. z o. o."), "allegro");
        assert_eq!(company_key("Żabka Polska S.A."), "zabka polska");
        assert_eq!(company_key("The Software House"), "software house");
        assert_eq!(company_key("Acme, Inc."), "acme");
        assert_eq!(company_key("Inc"), "inc");
    }

    #[test]
    fn similar_companies() {
        assert!(companies_similar("allegro", "allegro tech"));
        assert!(!companies_similar("allegro", "allegro"));
        assert!(!companies_similar("it", "it solutions"));
        assert!(!companies_similar("allegro", "zalando"));
    }

    #[test]
    fn titles_normalize_and_compare() {
        assert_eq!(
            title_key("Sr. Backend Engineer (k/m)"),
            "senior backend developer"
        );
        let a = title_key("Senior Backend Developer");
        let b = title_key("Backend Engineer");
        assert!(title_similarity(&a, &b) >= SIMILAR_TITLE);
        let c = title_key("Frontend Developer");
        assert!(title_similarity(&b, &c) < SIMILAR_TITLE);
        let d = title_key("Java Backend Developer");
        assert!(title_similarity(&b, &d) >= SIMILAR_TITLE);
    }

    #[test]
    fn url_keys_drop_tracking() {
        assert_eq!(
            url_key("https://www.linkedin.com/jobs/view/4012345678/?refId=abc&trackingId=x"),
            "linkedin.com/jobs/view/4012345678"
        );
        assert_eq!(
            url_key("https://www.linkedin.com/jobs/search/?currentJobId=401&keywords=rust"),
            "linkedin.com/jobs/search?currentjobid=401"
        );
        assert_eq!(
            url_key("https://justjoin.it/job-offer/acme-rust#apply"),
            "justjoin.it/job-offer/acme-rust"
        );
    }

    #[test]
    fn fts_queries_are_prefix_matches() {
        assert_eq!(fts_query("back-end  dev\""), "\"back\"* \"end\"* \"dev\"*");
        assert_eq!(fts_query("  "), "");
    }
}

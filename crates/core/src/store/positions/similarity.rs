//! Suggestions only. A partial title match never changes a position or its listings.
use std::collections::HashSet;

use rusqlite::{Transaction, params};

use crate::normalize::{company_key, title_key};
use crate::{Position, PositionGroup, Result, SalaryRange};

/// Preserve language names that would otherwise collapse to "developer".
fn words(title: &str) -> HashSet<String> {
    let title = title
        .to_lowercase()
        .replace("c++", "cpp")
        .replace("c#", "csharp");
    title_key(&title)
        .split_whitespace()
        .filter(|s| {
            !matches!(
                *s,
                "senior" | "mid" | "junior" | "with" | "and" | "for" | "the" | "of" | "in"
            )
        })
        .map(str::to_owned)
        .collect()
}

fn normalized(items: &[String]) -> HashSet<String> {
    items
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn comparable_pay(a: &SalaryRange, b: &SalaryRange) -> Option<bool> {
    if (a.contract, a.period, &a.currency) != (b.contract, b.period, &b.currency) {
        return None;
    }
    Some(a.min? <= b.max? && b.min? <= a.max?)
}

/// Require a shared role and corroborating details for generic or partial titles.
/// The SQL lookup has already established the normalized company and recency.
fn score(a: &Position, b: &Position) -> Option<usize> {
    if a.work_mode.is_some() && b.work_mode.is_some() && a.work_mode != b.work_mode {
        return None;
    }
    let levels = normalized(&a.seniority);
    let other_levels = normalized(&b.seniority);
    if !levels.is_empty() && !other_levels.is_empty() && levels.is_disjoint(&other_levels) {
        return None;
    }
    let left = words(&a.title);
    let right = words(&b.title);
    let common = left.intersection(&right).count();
    if common == 0 || 2 * common < left.len().max(right.len()) {
        return None;
    }
    // Shared technology (e.g. "Generative AI") cannot override different jobs.
    let roles = [
        "developer",
        "architect",
        "analyst",
        "manager",
        "consultant",
        "designer",
        "scientist",
        "tester",
    ];
    if roles.iter().any(|&r| left.contains(r))
        && roles.iter().any(|&r| right.contains(r))
        && !roles.iter().any(|&r| left.contains(r) && right.contains(r))
    {
        return None;
    }
    let skills = normalized(&a.skills);
    let other_skills = normalized(&b.skills);
    let shared = skills.intersection(&other_skills).count();
    let pay = a
        .salary
        .as_ref()
        .zip(b.salary.as_ref())
        .and_then(|(a, b)| comparable_pay(a, b));
    if pay == Some(false) {
        return None;
    }
    let evidence = shared.min(3) + usize::from(pay == Some(true));
    let same_title = a.title.eq_ignore_ascii_case(&b.title);
    let partial = common < left.len().min(right.len());
    let generic = left.intersection(&right).all(|word| {
        matches!(
            word.as_str(),
            "developer" | "software" | "specialist" | "manager" | "consultant"
        )
    });
    if (partial || generic || common == 1 && !same_title) && (evidence < 2 || shared == 0) {
        return None;
    }
    if common == 1 && evidence == 0 {
        return None;
    }
    Some(common + evidence + usize::from(same_title))
}

pub(super) fn suggest(tx: &Transaction<'_>, groups: &mut [PositionGroup], now: &str) -> Result<()> {
    // Look beyond the current filter and page. Use the stable position id to
    // break ties between postings imported in the same second.
    let mut candidates = tx.prepare(
        "SELECT l.payload FROM position_listings l JOIN positions p ON p.id=l.position_id
         WHERE l.company_key=?1 AND l.position_id<>?2 AND p.dismissed=0
           AND (l.first_seen, l.position_id) < (?3, ?2)
           AND coalesce(julianday(l.expires_at)>julianday(?4),1)
         ORDER BY l.first_seen DESC, l.position_id DESC LIMIT 100",
    )?;
    for group in groups {
        if group.dismissed || group.expired {
            continue;
        }
        let employer = company_key(&group.listings[0].company);
        if employer.is_empty() {
            continue;
        }
        let mut rows = candidates.query(params![employer, group.id, group.first_seen, now])?;
        let mut best = 0;
        while let Some(row) = rows.next()? {
            let other: Position = serde_json::from_str(&row.get::<_, String>(0)?)?;
            let score = group
                .listings
                .iter()
                .filter_map(|p| score(p, &other))
                .max()
                .unwrap_or(0);
            if score > best {
                best = score;
                group.duplicate_of = Some(other);
            }
        }
    }
    Ok(())
}

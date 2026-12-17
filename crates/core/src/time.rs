use jiff::Timestamp;
use jiff::civil::Date;

use crate::{Error, Result};

/// The current time as RFC 3339 in UTC, to the second.
pub(crate) fn now() -> String {
    Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Today in the local time zone, as YYYY-MM-DD.
pub(crate) fn today() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

/// Validates a YYYY-MM-DD date, or returns today when none is given.
pub(crate) fn date_or_today(date: Option<&str>, field: &str) -> Result<String> {
    match date.map(str::trim).filter(|d| !d.is_empty()) {
        None => Ok(today()),
        Some(text) => text.parse::<Date>().map(|d| d.to_string()).map_err(|_| {
            Error::invalid(format!(
                "{field} must be a date as YYYY-MM-DD, got {text:?}"
            ))
        }),
    }
}

/// Validates a YYYY or YYYY-MM date, as used for jobs and education.
pub(crate) fn year_month(value: &str, field: &str) -> Result<String> {
    let value = value.trim();
    let valid = match value.split_once('-') {
        None => value.len() == 4 && value.bytes().all(|b| b.is_ascii_digit()),
        Some((year, month)) => {
            year.len() == 4
                && year.bytes().all(|b| b.is_ascii_digit())
                && matches!(month.parse::<u8>(), Ok(1..=12))
                && month.len() == 2
        }
    };
    if valid {
        Ok(value.to_owned())
    } else {
        Err(Error::invalid(format!(
            "{field} must be YYYY or YYYY-MM, got {value:?}"
        )))
    }
}

/// Like [`year_month`] for optional dates; blank counts as absent.
pub(crate) fn optional_year_month(value: Option<String>, field: &str) -> Result<Option<String>> {
    match value.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => year_month(v, field).map(Some),
    }
}

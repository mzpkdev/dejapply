//! Types shared by the MCP server (JSON + JSON Schema) and the UI (TypeScript via ts-rs).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

text_enum! {
    /// Where an application stands.
    Status {
        Applied => "applied",
        /// Recruiter or HR screening.
        Screening => "screening",
        Interviewing => "interviewing",
        Offer => "offer",
        Rejected => "rejected",
        /// You withdrew.
        Withdrawn => "withdrawn",
        /// No reply after a reasonable wait.
        NoResponse => "no_response",
    }
}

text_enum! {
    WorkMode {
        Remote => "remote",
        Hybrid => "hybrid",
        Onsite => "onsite",
    }
}

text_enum! {
    /// Contract type a salary range applies to.
    Contract {
        /// B2B contract (invoice).
        B2b => "b2b",
        /// Employment contract (umowa o pracę, UoP).
        Employment => "employment",
        /// Civil-law contract (umowa zlecenie or umowa o dzieło).
        Mandate => "mandate",
        Other => "other",
    }
}

text_enum! {
    PayPeriod {
        Hour => "hour",
        Day => "day",
        Month => "month",
        Year => "year",
    }
}

text_enum! {
    /// Whether a change came from the MCP server or from the desktop app.
    Origin {
        Mcp => "mcp",
        Ui => "ui",
    }
}

text_enum! {
    /// Why an earlier application matched a duplicate check.
    MatchReason {
        /// Same posting URL, after removing tracking parameters.
        SameUrl => "same_url",
        /// Same job board and posting id.
        SamePostingId => "same_posting_id",
        SameCompany => "same_company",
        /// One company name contains the other, e.g. "Allegro" and "Allegro Tech".
        SimilarCompany => "similar_company",
        SameAgency => "same_agency",
        SimilarTitle => "similar_title",
    }
}

/// A salary range as the posting states it. Postings often list one per contract type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SalaryRange {
    pub contract: Contract,
    /// Lower bound, in whole currency units.
    #[serde(default)]
    pub min: Option<u32>,
    /// Upper bound, in whole currency units.
    #[serde(default)]
    pub max: Option<u32>,
    /// ISO 4217 code, e.g. "PLN", "EUR".
    pub currency: String,
    pub period: PayPeriod,
}

/// A question from the application form and the answer given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Answer {
    pub question: String,
    pub answer: String,
}

/// An application to record. Give `company`, `agency` or both.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct NewApplication {
    /// The employer. Leave out when a recruitment agency hides it.
    #[serde(default)]
    pub company: Option<String>,
    /// The recruitment agency, when the posting came through one.
    #[serde(default)]
    pub agency: Option<String>,
    /// Position title as the posting gives it.
    pub title: String,
    #[serde(default)]
    pub posting_url: Option<String>,
    /// Where the posting was found, e.g. "LinkedIn", "justjoin.it", "company site".
    #[serde(default)]
    pub source: Option<String>,
    /// The job board's own id for the posting, if it shows one.
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub work_mode: Option<WorkMode>,
    #[serde(default)]
    pub salaries: Vec<SalaryRange>,
    /// The full posting as markdown: responsibilities, requirements, benefits. It is kept
    /// because postings get taken down.
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub cover_letter: Option<String>,
    /// Questions from the application form and the answers given.
    #[serde(default)]
    pub answers: Vec<Answer>,
    /// Absolute path of the resume file that was sent. A copy is stored.
    /// Give this or `resumeId`, not both.
    #[serde(default)]
    pub resume_path: Option<String>,
    /// Short label for that resume file, e.g. "backend EN".
    #[serde(default)]
    pub resume_label: Option<String>,
    /// Id of a resume built in the tracker. Its PDF is exported now and stored as the file sent.
    #[serde(default)]
    pub resume_id: Option<i64>,
    /// Date applied, YYYY-MM-DD. Defaults to today.
    #[serde(default)]
    pub applied_on: Option<String>,
    /// A first note for the timeline.
    #[serde(default)]
    pub note: Option<String>,
}

/// What to look for among earlier applications. Give at least one field.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateQuery {
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub agency: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub posting_url: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub external_id: Option<String>,
}

/// A timeline entry to add: a status change, a note, or both.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct NewTimelineEvent {
    #[serde(default)]
    pub status: Option<Status>,
    #[serde(default)]
    pub note: Option<String>,
    /// YYYY-MM-DD. Defaults to today.
    #[serde(default)]
    pub occurred_on: Option<String>,
}

/// Filters for listing applications. All are optional.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields)]
pub struct SearchQuery {
    /// Words to find in company, agency, title, location or the posting text.
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub status: Option<Status>,
    /// At most this many results, newest first. Default 50, maximum 500.
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ApplicationSummary {
    pub id: i64,
    pub company: Option<String>,
    pub agency: Option<String>,
    pub title: String,
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub source: Option<String>,
    pub applied_on: String,
    pub status: Status,
    pub status_since: String,
}

/// A resume file as it was sent or exported, stored once per distinct content.
#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResumeFile {
    pub id: i64,
    pub file_name: String,
    pub label: Option<String>,
    pub sha256: String,
    /// Absolute path of the stored copy.
    pub path: String,
    pub size_bytes: u64,
    /// The built resume this PDF was exported from, if any.
    pub resume_id: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimelineEvent {
    pub id: i64,
    pub occurred_on: String,
    pub status: Option<Status>,
    pub note: Option<String>,
    pub origin: Origin,
    pub created_at: String,
}

/// An application with everything recorded about it.
#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Application {
    pub id: i64,
    pub company: Option<String>,
    pub agency: Option<String>,
    pub title: String,
    pub posting_url: Option<String>,
    pub source: Option<String>,
    pub external_id: Option<String>,
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub salaries: Vec<SalaryRange>,
    pub description: String,
    pub cover_letter: Option<String>,
    pub answers: Vec<Answer>,
    pub applied_on: String,
    pub status: Status,
    pub status_since: String,
    pub created_at: String,
    /// The resume file that was sent.
    pub resume_file: Option<ResumeFile>,
    /// Oldest first.
    pub timeline: Vec<TimelineEvent>,
}

/// An earlier application that matched a duplicate check.
#[derive(Debug, Clone, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DuplicateMatch {
    pub application: ApplicationSummary,
    pub reasons: Vec<MatchReason>,
    /// True when this is most likely the same position: same URL or posting id, or the same
    /// company or agency with a similar title.
    pub likely_duplicate: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecordOutcome {
    /// False when the application was not saved because it looks like a duplicate.
    pub recorded: bool,
    pub application: Option<Application>,
    /// Earlier applications that matched, likely duplicates first.
    pub matches: Vec<DuplicateMatch>,
    pub pending: Vec<crate::PendingApplication>,
}

use schemars::JsonSchema;
use serde::Serialize;
use ts_rs::TS;

/// Where the tracker keeps its data, and the state of its database.
#[derive(Debug, Serialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppInfo {
    pub data_dir: String,
    pub database_path: String,
    pub schema_version: u32,
    pub sqlite_version: String,
}

//! Storage and domain logic shared by the desktop app and the MCP server.
//!
//! Both processes open the same SQLite database in the user's data directory, so every
//! read and write goes through this crate.

#[macro_use]
mod text_enum;

mod error;
mod info;
mod migrations;
mod model;
pub mod normalize;
mod paths;
mod pdf;
mod profile;
mod resume;
mod store;
mod templates;
mod time;
mod watch;

pub use error::{Error, Result};
pub use info::AppInfo;
pub use model::*;
pub use paths::DataDir;
pub use profile::*;
pub use resume::*;
pub use store::Store;
pub use store::positions::*;
pub use store::submissions::*;
pub use watch::ChangeWatcher;

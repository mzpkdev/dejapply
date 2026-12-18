mod applications;
mod duplicates;
pub(crate) mod positions;
mod profile;
mod resume_files;
mod resumes;
pub(crate) mod submissions;

use std::time::Duration;

use rusqlite::{Connection, functions::FunctionFlags};

use crate::migrations::{MIGRATIONS, migrate};
use crate::{AppInfo, DataDir, Result};

/// An open tracker database. The desktop app and the MCP server each hold one,
/// on the same file.
pub struct Store {
    conn: Connection,
    data_dir: DataDir,
}

impl Store {
    /// Opens (creating if needed) the database in `data_dir` and applies pending migrations.
    pub fn open(data_dir: DataDir) -> Result<Self> {
        data_dir.create()?;
        let mut conn = Connection::open(data_dir.database())?;
        // WAL lets the app read while the MCP server writes; the busy timeout makes a
        // second writer wait for the lock instead of failing at once.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        migrate(&mut conn, MIGRATIONS)?;
        // SQLite's built-in lower() only handles ASCII.
        conn.create_scalar_function(
            "fold",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| Ok(crate::normalize::fold(&ctx.get::<String>(0)?)),
        )?;
        Ok(Self { conn, data_dir })
    }

    pub fn data_dir(&self) -> &DataDir {
        &self.data_dir
    }

    pub fn info(&self) -> Result<AppInfo> {
        let schema_version = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        let sqlite_version = self
            .conn
            .query_row("SELECT sqlite_version()", [], |row| row.get(0))?;
        Ok(AppInfo {
            data_dir: self.data_dir.path().display().to_string(),
            database_path: self.data_dir.database().display().to_string(),
            schema_version,
            sqlite_version,
        })
    }
}

/// Trims a text field, treating blank as absent.
fn clean(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn temp_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(DataDir::at(dir.path())).expect("open store");
        (dir, store)
    }

    #[test]
    fn opens_a_fresh_data_dir() -> Result<()> {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(DataDir::at(dir.path().join("nested")))?;
        let info = store.info()?;
        assert_eq!(info.schema_version, MIGRATIONS.len() as u32);
        assert!(store.data_dir().database().exists());
        assert!(store.data_dir().resumes().is_dir());
        Ok(())
    }

    #[test]
    fn a_second_connection_sees_commits() -> Result<()> {
        let (dir, app) = temp_store();
        let mut watcher = crate::ChangeWatcher::open(app.data_dir())?;
        let mut mcp = Store::open(DataDir::at(dir.path()))?;
        assert!(!watcher.changed()?);
        mcp.record_application(
            crate::NewApplication {
                company: Some("Acme".into()),
                title: "Backend Developer".into(),
                ..Default::default()
            },
            false,
            crate::Origin::Mcp,
        )?;
        assert!(watcher.changed()?);
        assert!(!watcher.changed()?);
        assert_eq!(app.search(&Default::default())?.len(), 1);
        Ok(())
    }
}

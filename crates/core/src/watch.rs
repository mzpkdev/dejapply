use rusqlite::{Connection, OpenFlags};

use crate::{DataDir, Result};

/// Notices commits made by other connections to the database, such as the MCP server
/// recording an application while the app is open. Poll [`ChangeWatcher::changed`].
pub struct ChangeWatcher {
    conn: Connection,
    version: i64,
}

impl ChangeWatcher {
    /// Opens a read-only connection. Open a [`crate::Store`] first so the database exists.
    pub fn open(data_dir: &DataDir) -> Result<Self> {
        let conn = Connection::open_with_flags(
            data_dir.database(),
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let version = data_version(&conn)?;
        Ok(Self { conn, version })
    }

    /// True once after each commit by another connection.
    pub fn changed(&mut self) -> Result<bool> {
        let version = data_version(&self.conn)?;
        let changed = version != self.version;
        self.version = version;
        Ok(changed)
    }
}

fn data_version(conn: &Connection) -> Result<i64> {
    Ok(conn.pragma_query_value(None, "data_version", |row| row.get(0))?)
}

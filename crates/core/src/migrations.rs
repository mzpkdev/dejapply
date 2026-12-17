use rusqlite::{Connection, Transaction};

use crate::{Error, Result};

/// Schema migrations, applied in order. Append new ones; never edit one that has shipped.
/// The database's `user_version` records how many have been applied.
pub(crate) const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_applications.sql"),
    include_str!("../migrations/0002_profile_and_resumes.sql"),
];

pub(crate) fn migrate(conn: &mut Connection, migrations: &[&str]) -> Result<u32> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let applied = schema_version(&tx)?;
    let known = u32::try_from(migrations.len()).unwrap_or(u32::MAX);
    if applied > known {
        return Err(Error::invalid(format!(
            "the database is at schema version {applied}, newer than this build knows \
             ({known}); update the app and MCP server (pnpm app:install)"
        )));
    }
    for (version, sql) in (1u32..).zip(migrations).skip(applied as usize) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
    }
    let version = schema_version(&tx)?;
    tx.commit()?;
    Ok(version)
}

fn schema_version(tx: &Transaction) -> Result<u32> {
    Ok(tx.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_newer_database() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        migrate(
            &mut conn,
            &[
                "CREATE TABLE a (id INTEGER);",
                "CREATE TABLE b (id INTEGER);",
            ],
        )?;
        let err = migrate(&mut conn, &["CREATE TABLE a (id INTEGER);"]).expect_err("newer");
        assert!(err.to_string().contains("schema version 2"), "{err}");
        Ok(())
    }

    #[test]
    fn applies_only_pending_migrations() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        let first = ["CREATE TABLE a (id INTEGER PRIMARY KEY);"];
        assert_eq!(migrate(&mut conn, &first)?, 1);

        let both = [first[0], "CREATE TABLE b (id INTEGER PRIMARY KEY);"];
        assert_eq!(migrate(&mut conn, &both)?, 2);
        // Running again is a no-op: re-creating table `a` would fail.
        assert_eq!(migrate(&mut conn, &both)?, 2);
        Ok(())
    }

    #[test]
    fn failed_migration_rolls_back() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        let broken = ["CREATE TABLE a (id INTEGER PRIMARY KEY);", "NOT SQL"];
        assert!(migrate(&mut conn, &broken).is_err());
        assert_eq!(migrate(&mut conn, &[])?, 0);
        Ok(())
    }
}

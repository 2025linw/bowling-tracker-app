use super::{Error, Result};
use rusqlite::Connection;

const MIGRATIONS: &[&str] = &[include_str!("migrations/001_initial.sql")];

pub fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction()?;

    let version: u32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if version as usize > MIGRATIONS.len() {
        return Err(Error::UnsupportedSchemaVersion {
            found: version,
            supported: MIGRATIONS.len(),
        });
    }

    for (index, migration) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        tx.execute_batch(migration)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
    }

    tx.commit()?;
    Ok(())
}

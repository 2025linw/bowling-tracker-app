mod error;
mod migrations;

pub use error::{Error, Result};

use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

#[derive(Debug, Clone)]
pub struct DBConn {
    conn: Arc<Mutex<Connection>>,
}

impl DBConn {
    pub fn connect() -> Result<Self> {
        let mut conn = Connection::open("./data/bowling_db.db3")?;

        conn.pragma_update(None, "foreign_keys", true)?;
        migrations::migrate(&mut conn)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn get_conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().expect("Database mutex poisoned")
    }

    pub fn with_conn<T>(&self, op: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let mut conn = self.conn.lock().expect("Database mutex poisoned");

        op(&mut conn)
    }
}

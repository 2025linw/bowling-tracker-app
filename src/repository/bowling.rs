use jiff::Timestamp;
use rusqlite::Row;
use uuid::Uuid;

use crate::{
    db::{DBConn, Result}, models::{Game, Session, SessionSummary},
};

#[derive(Debug, Clone)]
pub struct BowlingRepository {
    db: DBConn,
}

impl BowlingRepository {
    pub fn new(db: DBConn) -> Self {
        Self { db }
    }

    /// Gets all stored sessions and per-session statistics
    pub fn get_all_sessions(&self) -> Result<Vec<SessionSummary>> {
        let conn = self.db.get_conn();

        // get all sessions along with game count
        let mut stmt = conn.prepare_cached(
            "SELECT *
            FROM sessions
            ORDER BY played_at DESC, id ASC",
        )?;
        let session_iter = stmt.query_map([], Session::from_row)?;

        let mut sessions = Vec::new();
        for session_result in session_iter {
            sessions.push(session_result?.build_summary(Vec::new()));
        }
        Ok(sessions)
    }

    /// Gets a specific session by id and all games associated with the session
    pub fn get_session(&self, id: Uuid) -> Result<Session> {
        self.db.with_conn(|conn| {
            Ok(conn.query_one(
                "SELECT * FROM sessions WHERE id = ?1",
                (id,),
                Session::from_row,
            )?)
        })
    }

    /// Creates a session with a randomized id
    pub fn create_session(&self) -> Result<Session> {
        let timestamp = Timestamp::now();

        self.db.with_conn(|conn| {
            Ok(conn.query_one(
                "INSERT INTO sessions (id, played_at) VALUES (?1, ?2) RETURNING *",
                (Uuid::now_v7(), timestamp),
                Session::from_row,
            )?)
        })
    }
}

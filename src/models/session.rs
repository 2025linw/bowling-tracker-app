use jiff::Timestamp;
use rusqlite::{Result, Row};
use uuid::Uuid;

use crate::models::Game;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: Uuid,
    pub played_at: Timestamp,
}

impl Session {
    pub fn from_row(row: &Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            played_at: row.get("played_at")?,
        })
    }

    pub fn build_summary(self, games: Vec<Game>) -> SessionSummary {
        let Session { id, played_at } = self;

        let scores: Vec<u16> = games.iter().map(|game| game.score()).collect();

        let total_score = scores.iter().fold(0, |acc, score| acc + score);
        let average_score = total_score as f32 / games.len() as f32;
        let high_score = scores.iter().max().cloned().unwrap_or(0);

        SessionSummary {
            id,
            played_at,
            game_count: games.len(),
            total_score,
            average_score,
            high_score,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub id: Uuid,
    pub played_at: Timestamp,

    pub game_count: usize,
    pub total_score: u16,
    pub average_score: f32,
    pub high_score: u16,
}

use rusqlite::{Result, Row};
use uuid::Uuid;

use crate::models::Frame;

#[derive(Debug, Clone)]
pub struct Game {
    pub id: Uuid,
    pub session_id: Uuid,
    pub game_number: u32,

    pub frames: [Frame; 10],

    pub notes: Option<String>,
}

impl Game {
    pub fn from_row(row: &Row<'_>, frames: [Frame; 10]) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            session_id: row.get("session_id")?,
            game_number: row.get("game_number")?,
            frames,
            notes: row.get("notes")?,
        })
    }

    pub fn pin_fall(&self) -> u16 {
        let mut pin_fall = 0;

        for frame in &self.frames {
            pin_fall += frame.pin_fall();
        }

        pin_fall
    }

    pub fn score(&self) -> u16 {
        let mut rolls = Vec::with_capacity(21);
        for (index, frame) in self.frames.iter().enumerate() {
            let roll_count = if index == 9 {
                3
            } else if frame.rolls[0] == 10 {
                1
            } else {
                2
            };

            rolls.extend(
                frame.rolls[..roll_count]
                    .iter()
                    .map(|&pins| u16::from(pins)),
            )
        }

        let mut score = 0;
        let mut roll_index = 0;

        for _ in 0..9 {
            let first = rolls[roll_index];

            if first == 10 {
                // Strike: 10 plus next two rolls
                score += 10 + rolls[roll_index + 1] + rolls[roll_index + 2];
                roll_index += 1;
            } else {
                let frame_total = first + rolls[roll_index + 1];

                if frame_total == 10 {
                    score += 10 + rolls[roll_index + 2];
                } else {
                    score += frame_total;
                }

                roll_index += 2;
            }
        }

        score + rolls[roll_index..].iter().sum::<u16>()
    }
}

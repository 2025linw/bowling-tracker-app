use rusqlite::{Result, Row};

#[derive(Debug, Clone)]
pub struct Frame {
    pub rolls: [u8; 3],
}

impl Frame {
    pub fn from_row(row: &Row<'_>) -> Result<Self> {
        Ok(Self {
            rolls: [row.get("roll_1")?, row.get("roll_2")?, row.get("roll_3")?],
        })
    }

    pub fn pin_fall(&self) -> u16 {
        self.rolls.iter().fold(0, |acc, pins| acc + (*pins as u16))
    }
}

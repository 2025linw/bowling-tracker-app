CREATE TABLE IF NOT EXISTS sessions (
    id BLOB NOT NULL CHECK (length(id) = 16),
    played_at TEXT NOT NULL,

    PRIMARY KEY (id)
);

CREATE TABLE IF NOT EXISTS games (
    id BLOB NOT NULL CHECK (length(id) = 16),
    session_id BLOB NOT NULL,
    game_number INTEGER NOT NULL CHECK (game_number >= 1),

    notes TEXT,

    PRIMARY KEY (id),
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE,
    UNIQUE (session_id, game_number)
);

CREATE TABLE IF NOT EXISTS frames (
    game_id BLOB NOT NULL,
    frame_number INTEGER NOT NULL CHECK (frame_number BETWEEN 1 AND 10),

    roll_1 INTEGER NOT NULL CHECK (roll_1 BETWEEN 0 and 10),
    roll_2 INTEGER NOT NULL CHECK (roll_2 BETWEEN 0 and 10),
    roll_3 INTEGER NOT NULL CHECK (roll_3 BETWEEN 0 and 10),

    PRIMARY KEY (game_id, frame_number),
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

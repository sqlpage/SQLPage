CREATE TABLE example_cards (
    title TEXT NOT NULL,
    folder TEXT NOT NULL UNIQUE,
    db_engine TEXT,
    description TEXT NOT NULL
);

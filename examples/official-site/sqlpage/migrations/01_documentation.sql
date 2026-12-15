CREATE TABLE reference_category (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    sort_order INTEGER NOT NULL
);

CREATE TABLE component (
    name TEXT PRIMARY KEY,
    description TEXT NOT NULL DEFAULT '',
    icon TEXT,
    introduced_in_version TEXT,
    catalog_category TEXT REFERENCES reference_category(id),
    catalog_summary TEXT
);

CREATE TABLE parameter (
    component TEXT NOT NULL REFERENCES component(name) ON DELETE CASCADE,
    top_level BOOLEAN NOT NULL,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK (type IN (
        'BOOLEAN', 'COLOR', 'HTML', 'ICON', 'INTEGER', 'JSON', 'REAL', 'TEXT', 'TIMESTAMP', 'URL'
    )),
    optional BOOLEAN NOT NULL,
    description_md TEXT NOT NULL,
    PRIMARY KEY (component, top_level, name)
);

CREATE TABLE example (
    component TEXT NOT NULL REFERENCES component(name) ON DELETE CASCADE,
    number INTEGER NOT NULL CHECK (number > 0),
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    path TEXT UNIQUE,
    source TEXT,
    preview BOOLEAN AS (path IS NOT NULL AND path NOT LIKE '%.standalone.sql'),
    CHECK ((path IS NULL) = (source IS NULL)),
    PRIMARY KEY (component, number)
);

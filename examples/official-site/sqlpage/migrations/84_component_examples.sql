-- Small datasets shared by the runnable reference examples.
CREATE TABLE demo_ships (name TEXT PRIMARY KEY, class TEXT NOT NULL);
INSERT INTO demo_ships VALUES
    ('Enterprise NCC-1701', 'Constitution'), ('Exeter NCC-1672', 'Constitution'),
    ('Enterprise NCC-1701-D', 'Galaxy'), ('Odyssey NCC-71832', 'Galaxy');

CREATE TABLE demo_fruits (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO demo_fruits VALUES (1, 'Orange'), (2, 'Apple'), (3, 'Banana');

CREATE TABLE demo_projects (id INTEGER PRIMARY KEY, name TEXT NOT NULL, initial_status TEXT NOT NULL);
INSERT INTO demo_projects VALUES (1, 'Website', 'Available'), (2, 'Mobile app', 'In use'), (3, 'Archive', 'Removed');
CREATE TABLE demo_tasks (id INTEGER PRIMARY KEY, project_id INTEGER REFERENCES demo_projects, task TEXT NOT NULL);
INSERT INTO demo_tasks VALUES (1, 1, 'Design navigation'), (2, 1, 'Publish documentation'), (3, 2, 'Test notifications');

-- One checkout per date, with an amount in whole dollars.
CREATE TABLE demo_orders (ordered_on TEXT PRIMARY KEY, amount INTEGER NOT NULL);
INSERT INTO demo_orders VALUES
    ('2025-01-02', 20), ('2025-02-01', 35), ('2025-02-28', 10),
    ('2025-03-20', 80), ('2025-03-27', 45), ('2025-03-31', 60);

CREATE TABLE demo_readings (measured_at TEXT PRIMARY KEY, temperature INTEGER, latency_ms INTEGER);
INSERT INTO demo_readings VALUES
    ('2024-05-01T08:00:00Z', 52, 120), ('2024-05-01T09:00:00Z', 58, 134),
    ('2024-05-01T10:00:00Z', 71, 128), ('2024-05-01T11:00:00Z', 83, 141),
    ('2024-05-01T12:00:00Z', 94, 512), ('2024-05-01T13:00:00Z', 76, 470),
    ('2024-05-01T14:00:00Z', 63, 156);

-- Each browser can keep one sample entry. The form handler expires old entries.
CREATE TABLE demo_entries (
    token TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60),
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX demo_entries_updated_at ON demo_entries(updated_at);

-- A one-pixel GIF, stored as binary rather than as an encoded data URL.
CREATE TABLE demo_images (id INTEGER PRIMARY KEY, filename TEXT NOT NULL, content BLOB NOT NULL);
INSERT INTO demo_images VALUES (1, 'sample.gif', X'47494638396101000100800000000000FFFFFF21F90401000000002C00000000010001000002024401003B');

CREATE TABLE component(
    name TEXT PRIMARY KEY,
    description TEXT NOT NULL,
    icon TEXT, -- icon name from tabler icon
    introduced_in_version TEXT
);

CREATE TABLE parameter_type(
    name TEXT PRIMARY KEY
);
INSERT INTO parameter_type(name) VALUES
    ('BOOLEAN'), ('COLOR'), ('HTML'), ('ICON'), ('INTEGER'), ('JSON'), ('REAL'), ('TEXT'), ('TIMESTAMP'), ('URL');

CREATE TABLE parameter(
    top_level BOOLEAN DEFAULT FALSE,
    name TEXT,
    component TEXT REFERENCES component(name) ON DELETE CASCADE,
    description TEXT,
    description_md TEXT,
    type TEXT REFERENCES parameter_type(name) ON DELETE CASCADE,
    optional BOOLEAN DEFAULT FALSE,
    PRIMARY KEY (component, top_level, name)
);

CREATE TABLE example(
    component TEXT REFERENCES component(name) ON DELETE CASCADE,
    description TEXT,
    properties JSON,
    FOREIGN KEY (component) REFERENCES component(name) ON DELETE CASCADE
);

-- The reference shows the SQL and renders the same stored component rows.
-- Arrays with several items become repeated column aliases, as in handwritten SQLPage files.
CREATE VIEW example_with_source AS
SELECT example.rowid AS example_id,
    row_number() OVER (PARTITION BY component ORDER BY example.rowid) AS example_number,
    example.*,
    (SELECT group_concat('select' || char(10) || (
        WITH fields AS (
            SELECT field.key AS name, coalesce(item.type, field.type) AS type,
                CASE WHEN item.key IS NULL THEN field.value ELSE item.value END AS value
            FROM json_each(statement.value) AS field
            LEFT JOIN json_each(
                CASE WHEN field.type = 'array' AND json_array_length(field.value) > 1 THEN field.value END
            ) AS item ON true
        )
        SELECT group_concat('    ' || CASE type
                WHEN 'true' THEN 'TRUE'
                WHEN 'false' THEN 'FALSE'
                WHEN 'array' THEN 'JSON(' || quote(value) || ')'
                WHEN 'object' THEN 'JSON(' || quote(value) || ')'
                ELSE quote(value)
            END || format(' as "%w"', name), ',' || char(10))
        FROM fields
    ) || ';', char(10) || char(10)) FROM json_each(example.properties) AS statement) AS source
FROM example;

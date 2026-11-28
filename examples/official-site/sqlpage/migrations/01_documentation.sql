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



INSERT INTO component(name, icon, description) VALUES
    ('csv', 'download', 'Lets the user download data as a CSV file.
Each column from the items in the component will map to a column in the resulting CSV.

When `csv` is used as a **header component** (without a [shell](?component=shell)), it will trigger a download of the CSV file directly on page load.
If the csv file to download is large, we recommend using this approach.

When used inside a page (after calling the shell component), this will add a button to the page that lets the user download the CSV file.
The button will need to load the entire contents of the CSV file in memory, inside the browser, even if the user does not click on it.
If the csv file to download is large, we recommend using this component without a shell component in order to efficiently stream the data to the browser.
');

INSERT INTO parameter(component, name, description, type, top_level, optional) SELECT 'csv', * FROM (VALUES
    -- top level
    ('separator', 'How individual values should be separated in the CSV. "," by default, set it to "\t" for tab-separated values.', 'TEXT', TRUE, TRUE),
    ('title', 'The text displayed on the download button.', 'TEXT', TRUE, FALSE),
    ('filename', 'The name of the file that should be downloaded (without the extension).', 'TEXT', TRUE, TRUE),
    ('icon', 'Name of the icon (from tabler-icons.io) to display in the button. Ignored when used as a header component.', 'ICON', TRUE, TRUE),
    ('color', 'Color of the button. Ignored when used as a header component.', 'COLOR', TRUE, TRUE),
    ('size', 'The size of the button (e.g., sm, lg). Ignored when used as a header component.', 'TEXT', TRUE, TRUE),
    ('bom', 'Whether to include a Byte Order Mark (a special character indicating the character encoding) at the beginning of the file. This is useful for Excel compatibility.', 'BOOLEAN', TRUE, TRUE)
) x;

INSERT INTO example(component, description, properties) VALUES
    ('csv', '
### Header component: creating a CSV download URL

You can create a page that will trigger a download of the CSV file when the user visits it.
The contents will be streamed efficiently from the database to the browser, without being fully loaded in memory.
This makes it possible to download even very large files without overloading the database server, the web server, or the client''s browser.

#### `csv_download.sql`

```sql
select ''csv'' as component, ''example.csv'' as filename;
SELECT * FROM my_large_table;
```

Link to `csv_download.sql` from a separate page with the button below. Opening the link starts the download without embedding the CSV data in the page that contains the button.
',
        json('[{"component":"button"}, {"title": "Download my data", "link": "/examples/csv_download.sql"}]')),
    ('csv', '
### CSV download button

This will generate a button to download the CSV file.
The button element itself will embed the entire contents of the CSV file, so it should not be used for large files.
The file will be entirely loaded in memory on the user''s browser, even if the user does not click on the button.
For smaller files, this is easier and faster to use than creating a separate SQL file to generate the CSV.
',
        json('[{"component":"csv", "title": "Download my data", "filename": "people", "icon": "file-download", "color": "green", "separator": ";", "bom": true}, '||
        '{"Forename": "Ophir", "Surname": "Lojkine", "Pseudonym": "lovasoa"},' ||
        '{"Forename": "Linus", "Surname": "Torvalds", "Pseudonym": "torvalds"}]'));

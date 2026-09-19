INSERT INTO reference_category (id, title, sort_order) VALUES
    ('display-data', 'Display data', 1),
    ('forms-and-feedback', 'Forms and feedback', 2),
    ('navigation', 'Navigation', 3),
    ('page-layout', 'Page layout and content', 4),
    ('http-responses', 'HTTP responses', 5),
    ('server-logic', 'Server logic', 6),
    ('request-data', 'Request data', 1),
    ('links-and-routing', 'Links and routing', 2),
    ('files-and-uploads', 'Files and uploads', 3),
    ('identity-and-security', 'Identity and security', 4),
    ('external-services', 'External services', 5),
    ('server-and-runtime', 'Server and runtime', 6);

ALTER TABLE sqlpage_functions ADD COLUMN catalog_category TEXT REFERENCES reference_category(id);
ALTER TABLE sqlpage_functions ADD COLUMN catalog_summary TEXT;
ALTER TABLE sqlpage_function_parameters ADD COLUMN optional BOOLEAN NOT NULL DEFAULT FALSE;

INSERT INTO component (name, icon, introduced_in_version, catalog_category) VALUES
    ('alert', 'alert-triangle', NULL, 'forms-and-feedback'),
    ('authentication', 'lock', '0.7.2', 'server-logic'),
    ('badge', 'label', '0.49.0', 'display-data'),
    ('big_number', 'chart-area', '0.28.0', 'display-data'),
    ('breadcrumb', 'dots', '0.18.0', 'navigation'),
    ('button', 'hand-click', '0.14.0', 'forms-and-feedback'),
    ('card', 'credit-card', NULL, 'display-data'),
    ('carousel', 'carousel-horizontal', '0.18.3', 'display-data'),
    ('chart', 'timeline', NULL, 'display-data'),
    ('code', 'code', '0.19.0', 'page-layout'),
    ('columns', 'columns', '0.29.0', 'page-layout'),
    ('cookie', 'cookie', NULL, 'http-responses'),
    ('csv', 'download', NULL, 'http-responses'),
    ('datagrid', 'grid-dots', NULL, 'display-data'),
    ('debug', 'bug', NULL, 'server-logic'),
    ('divider', 'separator', '0.18.0', 'page-layout'),
    ('download', 'download', '0.37.0', 'http-responses'),
    ('dynamic', 'repeat', NULL, 'server-logic'),
    ('empty_state', 'info-circle', '0.35.0', 'forms-and-feedback'),
    ('facet', 'filter', '0.46.0', 'navigation'),
    ('foldable', 'chevrons-down', '0.29.0', 'page-layout'),
    ('form', 'cursor-text', NULL, 'forms-and-feedback'),
    ('hero', 'home', NULL, 'page-layout'),
    ('html', 'html', '0.25.0', 'page-layout'),
    ('http_header', 'world-www', NULL, 'http-responses'),
    ('json', 'code', '0.9.0', 'http-responses'),
    ('list', 'list', NULL, 'display-data'),
    ('log', 'logs', '0.37.1', 'server-logic'),
    ('login', 'password-user', '0.39.0', 'forms-and-feedback'),
    ('map', 'map', '0.8.0', 'display-data'),
    ('modal', 'app-window', '0.36.0', 'forms-and-feedback'),
    ('pagination', 'sailboat-2', '0.40.0', 'navigation'),
    ('redirect', 'arrow-right', '0.7.2', 'http-responses'),
    ('rss', 'rss', '0.20.0', 'http-responses'),
    ('shell', 'layout-navbar', NULL, 'page-layout'),
    ('status_bar', 'layout-bottombar', '0.49.0', 'navigation'),
    ('status_code', 'error-404', NULL, 'http-responses'),
    ('steps', 'dots-circle-horizontal', NULL, 'navigation'),
    ('tab', 'row-insert-bottom', '0.9.5', 'navigation'),
    ('table', 'table', NULL, 'display-data'),
    ('text', 'align-left', NULL, 'page-layout'),
    ('timeline', 'git-commit', '0.13.0', 'display-data'),
    ('title', 'letter-case-upper', '0.19.0', 'page-layout'),
    ('toast', 'notification', '0.46.0', 'forms-and-feedback'),
    ('tracking', 'timeline-event-text', '0.18.0', 'display-data');

-- The catalog, topic navigation, and reference pages use the same entries and links.
CREATE VIEW reference_entry AS
WITH entries AS (
    SELECT 'component' AS kind, name, icon, catalog_category, catalog_summary,
        description AS description_md, introduced_in_version, NULL AS return_type,
        '/component.sql?component=' || name AS link,
        (SELECT count(*) FROM example WHERE example.component = component.name) AS example_count,
        NULL AS arguments
    FROM component
    UNION ALL
    SELECT 'function', name, icon, catalog_category, catalog_summary,
        description_md, introduced_in_version, return_type, '/functions.sql?function=' || name, NULL,
        coalesce((SELECT group_concat(CASE WHEN optional THEN '[' || name || ']' ELSE name END, ', ' ORDER BY "index")
            FROM sqlpage_function_parameters WHERE "function" = f.name), '')
    FROM sqlpage_functions AS f
)
SELECT kind, name, icon, link, description_md, introduced_in_version, return_type, example_count, arguments,
    coalesce(category.id, 'other') AS category_id,
    coalesce(category.title, 'Other') AS category_title,
    coalesce(category.sort_order, 99) AS category_order,
    coalesce(catalog_summary, substr(trim(description_md, char(10) || ' #'), 1,
        instr(trim(description_md, char(10) || ' #') || char(10), char(10)) - 1)) AS summary
FROM entries
LEFT JOIN reference_category AS category ON category.id = entries.catalog_category;

-- The section is part of the anchor: a component can accept the same name at both levels.
CREATE VIEW reference_parameter AS
WITH fields AS (
    SELECT 'component' AS kind, component AS entry,
        CASE WHEN top_level THEN 'top-level-parameters' ELSE 'row-level-parameters' END AS section,
        name, type, optional, description_md, optional AS position
    FROM parameter
    UNION ALL
    SELECT 'function', "function", 'parameters', name, type, optional, description_md, "index"
    FROM sqlpage_function_parameters
), sections(section, title, introduction, section_order) AS (VALUES
    ('top-level-parameters', 'Top-level parameters', 'Set these in the SELECT that names the component.', 1),
    ('row-level-parameters', 'Row-level parameters', 'Return these columns in the rows that follow the component.', 2),
    ('parameters', 'Parameters', NULL, 1)
)
SELECT fields.*, title, introduction, section_order, section || '-' || name AS anchor
FROM fields JOIN sections USING (section);

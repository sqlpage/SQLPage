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

UPDATE sqlpage_function_parameters SET optional = TRUE WHERE ("function", name) IN (
    ('exec', 'arguments...'),
    ('hmac', 'algorithm'),
    ('link', 'parameters'), ('link', 'fragment'),
    ('oidc_logout_url', 'redirect_uri'),
    ('persist_uploaded_file', 'destination_folder'), ('persist_uploaded_file', 'allowed_extensions'), ('persist_uploaded_file', 'mode'),
    ('persist_uploaded_files', 'destination_folder'), ('persist_uploaded_files', 'allowed_extensions'), ('persist_uploaded_files', 'mode'),
    ('run_sql', 'parameters'),
    ('set_variable', 'value'),
    ('variables', 'method')
);

INSERT INTO component (name, icon, introduced_in_version, catalog_category) VALUES
    ('alert', 'alert-triangle', NULL, 'forms-and-feedback'),
    ('authentication', 'lock', '0.7.2', 'server-logic'),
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

WITH copy(name, category, summary) AS (VALUES
    ('client_ip', 'request-data', 'Get the IP address of the client making the request.'),
    ('cookie', 'request-data', 'Read a named cookie from the incoming request.'),
    ('header', 'request-data', 'Read the value of one HTTP request header.'),
    ('headers', 'request-data', 'Read all HTTP request headers as a JSON object.'),
    ('path', 'request-data', 'Get the URL path of the current request.'),
    ('protocol', 'request-data', 'Identify whether the request used HTTP or HTTPS.'),
    ('request_body', 'request-data', 'Read the raw request body as text.'),
    ('request_body_base64', 'request-data', 'Read a binary request body as a Base64 string.'),
    ('request_method', 'request-data', 'Get the HTTP method, such as GET or POST.'),
    ('variables', 'request-data', 'Read request or page variables as a JSON object.'),

    ('link', 'links-and-routing', 'Build a page URL with optional query parameters and a fragment.'),
    ('regex_match', 'links-and-routing', 'Match text against a regular expression and extract capture groups.'),
    ('set_variable', 'links-and-routing', 'Build a link to this page with a query parameter changed or removed.'),
    ('url_encode', 'links-and-routing', 'Encode text for use in a URL.'),

    ('persist_uploaded_file', 'files-and-uploads', 'Save an uploaded file and return its path.'),
    ('persist_uploaded_files', 'files-and-uploads', 'Save multiple uploads from one field and return their file details.'),
    ('read_file_as_data_url', 'files-and-uploads', 'Read a file as a data URL for embedding in a page.'),
    ('read_file_as_text', 'files-and-uploads', 'Read the text of a UTF-8 file from the web root.'),
    ('uploaded_file_mime_type', 'files-and-uploads', 'Read the media type supplied by the browser for an uploaded file.'),
    ('uploaded_file_name', 'files-and-uploads', 'Read the original filename supplied by the browser.'),
    ('uploaded_file_path', 'files-and-uploads', 'Get the temporary path of an uploaded file.'),

    ('basic_auth_password', 'identity-and-security', 'Read the password sent with HTTP Basic authentication.'),
    ('basic_auth_username', 'identity-and-security', 'Read the username sent with HTTP Basic authentication.'),
    ('hash_password', 'identity-and-security', 'Hash a password with Argon2id for storage.'),
    ('hmac', 'identity-and-security', 'Sign data with a shared secret using HMAC.'),
    ('oidc_logout_url', 'identity-and-security', 'Build a sign-out URL for an OpenID Connect session.'),
    ('random_string', 'identity-and-security', 'Generate a cryptographically secure random string.'),
    ('user_info', 'identity-and-security', 'Read a named claim for the signed-in user.'),
    ('user_info_token', 'identity-and-security', 'Read all claims from the user''s OpenID Connect ID token.'),

    ('fetch', 'external-services', 'Send an HTTP request and read the response body.'),
    ('fetch_with_meta', 'external-services', 'Send an HTTP request and read its status, headers, and body.'),
    ('send_mail', 'external-services', 'Send email with optional attachments through an SMTP server.'),

    ('configuration_directory', 'server-and-runtime', 'Locate the directory for SQLPage configuration and templates.'),
    ('current_working_directory', 'server-and-runtime', 'Get the working directory of the SQLPage server process.'),
    ('environment_variable', 'server-and-runtime', 'Read a named environment variable from the server.'),
    ('exec', 'server-and-runtime', 'Run a program on the server and capture its output.'),
    ('run_sql', 'server-and-runtime', 'Run another SQLPage file and return its rows as JSON.'),
    ('version', 'server-and-runtime', 'Read the version of SQLPage serving the page.'),
    ('web_root', 'server-and-runtime', 'Locate the directory that holds the site''s public files.')
)
UPDATE sqlpage_functions SET (catalog_category, catalog_summary) = (copy.category, copy.summary)
FROM copy WHERE sqlpage_functions.name = copy.name;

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

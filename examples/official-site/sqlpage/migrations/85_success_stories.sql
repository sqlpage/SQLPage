CREATE TABLE success_story (
    slug TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    details_md TEXT NOT NULL,
    source_url TEXT NOT NULL,
    project_url TEXT,
    tags TEXT NOT NULL CHECK (json_valid(tags))
);

INSERT INTO success_story (slug, title, summary, details_md, source_url, project_url, tags) VALUES
(
    'greater-lincolnshire-species-data-bank',
    'Greater Lincolnshire species data bank',
    'The Greater Lincolnshire Nature Partnership publishes local species records, statistics, and maps in one searchable site.',
    'The site brings together distribution maps, recording statistics, conservation designations, and other information for each species. Visitors can search for a species or browse a group. The application runs on FreeBSD and MariaDB.

![Species data sheet in the Greater Lincolnshire species data bank](/assets/stories/glsdb.jpg)',
    'https://github.com/sqlpage/SQLPage/discussions/1116',
    'https://glincsson.glnp.org.uk/',
    '["Public data", "MariaDB"]'
),
(
    'badmobil',
    'Bad’Mobil archaeological field records',
    'Archaeologists use a browser to enter excavation records in the field and view them on a map.',
    'The B.A.D.A.S.S. project uses PostgreSQL and PostGIS to store both excavation records and their locations. Bad’Mobil is the SQLPage interface. It gives the excavation team access to those records in the field and lets them view spatial data alongside the written observations.',
    'https://www.postgresql.eu/events/pgconfeu2024/schedule/session/5707-unearthing-the-past-with-postgresql-how-open-source-is-revolutionizing-digital-archaeology/',
    '/blog.sql?post=How+archaeology+is+gradually+entering+the+era+of+free+software',
    '["Fieldwork", "PostgreSQL"]'
),
(
    'coop-therm',
    'CO-OP renovation monitoring',
    'A home renovation project compares indoor and outdoor temperature and humidity to see how materials perform.',
    'CO-OP Therm imports CSV readings from data loggers and uses PostgreSQL to compare sensors over the same period or a single sensor across different periods. Users can narrow the date range, view the measurements as charts, and export the underlying data.',
    'https://github.com/sqlpage/SQLPage/discussions/1242',
    'https://github.com/SebastiendOrnano/coop_pg/tree/main/e_project_therm',
    '["Analytics", "Fieldwork", "PostgreSQL"]'
),
(
    'sap-message-analysis',
    'SAP message analysis',
    'A data engineer replaced a set of manually run queries with a browser interface for validating SAP messages.',
    'The team checks batches of messages when onboarding a plant or investigating an issue. The application converts messages from XML to JSON, flattens them into DuckDB, and presents the results in SQLPage over ODBC. A validation page generates SQL the team can run against its production database.',
    'https://github.com/sqlpage/SQLPage/discussions/1167',
    NULL,
    '["Analytics", "Internal tools", "DuckDB"]'
),
(
    'audit-management',
    'Audit management system',
    'A team rebuilt a Microsoft Access application for planning and tracking audits as a SQLPage web app.',
    'The application brings audit milestones, work items, team schedules, and individual to-do lists into one place. Audit leads can edit the audits they run, while administrators have broader access. The author shared screenshots of the workflow and scheduling views.',
    'https://github.com/sqlpage/SQLPage/discussions/950',
    NULL,
    '["Internal tools"]'
),
(
    'retail-performance',
    'Retail performance monitoring',
    'Store managers and e-commerce teams use one application to track sales, traffic, and financial targets.',
    'A head of data built the application to bring revenue, traffic, marketing spend, and product performance together. Store managers can look up past results and bestsellers, while e-commerce teams can track conversion over time. Users can also add comments directly from the reporting views.',
    '/blog.sql?post=How+I+built+a+360%C2%B0+performance+monitoring+tool+with+SQL+Queries',
    NULL,
    '["Analytics", "Internal tools"]'
),
(
    'stickerei-handwerk',
    'Stickerei Handwerk',
    'A Swiss embroidery workshop uses a small public website to showcase its work.',
    'The maker built the site with SQLPage as a simple portfolio. It introduces the workshop and explains the two stages of its work: digitizing the embroidery pattern and stitching it.',
    'https://github.com/sqlpage/SQLPage/discussions/1588',
    'https://stickereihandwerk.com/',
    '["Public websites"]'
),
(
    'web-share',
    'Web Share file sharing',
    'A self-hosted application lets people share folders on a local network over HTTP or WebDAV.',
    'The SQLPage application gives each share password protection. The person who publishes a share can write to it, and the users they invite get read-only access. The author describes running it with a SQLite database.',
    'https://github.com/sqlpage/SQLPage/issues/1555',
    'https://codeberg.org/jmlFrench/web-share',
    '["Internal tools", "SQLite"]'
);

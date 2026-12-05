/*
Freeze table headers and columns

`freeze_columns` keeps the first column visible when scrolling sideways. `freeze_headers` keeps the column names visible when scrolling down. The footer in this example scrolls normally; set `freeze_footers` to pin it too.
*/
select
    'table' as "component",
    TRUE as "freeze_columns",
    TRUE as "freeze_headers";

select
    'SQL Execution' as "feature",
    'Fully compatible with existing databases SQL dialects, executes any SQL query.' as "description",
    'Short learning curve, easy to use, interoperable with existing tools.' as "benefits";

select
    'Data Visualization' as "feature",
    'Automatic visualizations of query results: graphs, plots, pie charts, heatmaps, etc.' as "description",
    'Quickly analyze data trends, attractive and easy to understand, no external visualization tools or languages to learn.' as "benefits";

select
    'User Authentication' as "feature",
    'Supports user sessions, from basic auth to single sign-on.' as "description",
    'Secure, enforces access control policies, and provides a customizable security layer.' as "benefits";

select
    'APIs' as "feature",
    'Allows building JSON REST APIs and integrating with external APIs.' as "description",
    'Enables automation and integration with other platforms, facilitates data exchange.' as "benefits";

select
    'Files' as "feature",
    'File uploads, downloads and processing. Supports local filesystem and database storage.' as "description",
    'Convenient file management, secure data handling, flexible storage options, integrates with existing systems.' as "benefits";

select
    'Maps' as "feature",
    'Supports GeoJSON and is compatible with GIS data for map visualization.' as "description",
    'Geospatial data representation, integrates with geographic information systems.' as "benefits";

select
    'Custom Components' as "feature",
    'Build advanced features using HTML, JavaScript, and CSS.' as "description",
    'Tailor-made user experiences, easy to implement custom UI requirements.' as "benefits";

select
    'Forms' as "feature",
    'Insert and update data in databases based on user input.' as "description",
    'Simplified data input and management, efficient user interactions with databases.' as "benefits";

select
    'DB Compatibility' as "feature",
    'Works with MySQL, PostgreSQL, SQLite, Microsoft SQL Server and compatible databases.' as "description",
    'Broad compatibility with popular database systems, ensures seamless integration.' as "benefits";

select
    'Security' as "feature",
    'Built-in protection against common web vulnerabilities: no SQL injection, no XSS.' as "description",
    'Passes audits and security reviews, reduces the risk of data breaches.' as "benefits";

select
    'Performance' as "feature",
    'Designed for performance, with a focus on efficient data processing and minimal overhead.' as "description",
    'Quickly processes large datasets, handles high volumes of requests, and minimizes server load.' as "benefits";

select
    TRUE as "_sqlpage_footer",
    'Summary' as "feature",
    'Summarizes the features of the product.' as "description",
    'Provides a quick overview of the product''s features and benefits.' as "benefits";

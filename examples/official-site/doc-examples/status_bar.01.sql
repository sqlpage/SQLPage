/*
A query workspace status bar

A query workspace shows the database connection, row count, and a link to the function reference. Omit `fixed` to pin this bar to the bottom of the screen.
*/
select
    'status_bar' as "component",
    'Query status' as "label",
    FALSE as "fixed";

select
    'Connected' as "title",
    'database' as "icon",
    'green' as "color",
    'Connected to the reporting database' as "tooltip";

select '24 rows' as "title";

select
    'SQL functions' as "title",
    'book' as "icon",
    '/functions.sql' as "link";

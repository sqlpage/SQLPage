/*
Description of a link and selection of the current page
*/
select 'breadcrumb' as "component";

select
    'Home' as "title",
    '/' as "link",
    TRUE as "active";

select
    'Articles' as "title",
    '/blog.sql' as "link",
    'Stay informed with the latest news' as "description";

select
    'JSON in SQL' as "title",
    '/blog.sql?post=JSON%20in%20SQL%3A%20A%20Comprehensive%20Guide' as "link",
    'Learn advanced json functions for MySQL, SQLite, PostgreSQL, and SQL Server' as "description";

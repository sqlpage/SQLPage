/*
A list with rich text descriptions

This example illustrates creating a nice list where each item has a title, a description, an image, and a link to another page.

> Be careful, nested links are not supported. If you use the list's `link` property, then your markdown `description_md` should not contain any link.
*/
select
    'list' as "component",
    TRUE as "wrap";

select
    'SQL Websites' as "title",
    '/favicon.ico' as "image_url",
    'Write SQL, get a website. SQLPage is a **SQL**-based **site** generator for **PostgreSQL**, **MySQL**, **SQLite** and **SQL Server**.' as "description_md",
    '/' as "link";

select
    'SQL Forms' as "title",
    'https://upload.wikimedia.org/wikipedia/commons/b/b6/FileStack_retouched.jpg' as "image_url",
    'Easily collect data **from users to your database** using the *form* component. Handle the data in SQL with `INSERT` or `UPDATE` queries.' as "description_md",
    '/component.sql?component=form' as "link";

select
    'SQL Maps' as "title",
    'https://upload.wikimedia.org/wikipedia/commons/1/15/Vatican_City_map_EN.png' as "image_url",
    'Show database contents on a map using the *map* component. Works well with *PostGIS* and *SpatiaLite*.' as "description_md",
    '/component.sql?component=map' as "link";

select
    'Advanced features' as "title",
    'settings' as "icon",
    '[Authenticate users](/component.sql?component=authentication), [edit data](/component.sql?component=form), [generate an API](/component.sql?component=json), [maintain your database schema](/your-first-sql-website/migrations.sql), and more.' as "description_md";

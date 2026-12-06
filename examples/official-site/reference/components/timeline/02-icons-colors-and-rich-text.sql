/*
A full-fledged timeline with icons, colors, and rich text descriptions
*/
select 'timeline' as "component";

select
    'v0.13.0 was just released !' as "title",
    'https://github.com/sqlpage/SQLPage/releases/' as "link",
    '2023-10-16' as "date",
    'brand-github' as "icon",
    'green' as "color",
    'This version introduces the `timeline` component.' as "description_md";

select
    'They are talking about us...' as "title",
    '[This article](https://www.postgresql.org/about/news/announcing-sqlpage-build-dynamic-web-applications-in-sql-2672/) on the official PostgreSQL website mentions SQLPage.' as "description_md",
    '2023-07-12' as "date",
    'database' as "icon",
    'blue' as "color";

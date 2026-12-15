/*
An advanced example of carousel with controls
*/
select
    'carousel' as "component",
    'SQL web apps' as "title",
    10 as "width",
    TRUE as "center",
    TRUE as "controls",
    TRUE as "auto";

select
    '/sqlpage_cover_image.webp' as "image",
    'SQLPage is modern' as "title",
    'Built by engineers who have built so many web applications the old way, they decided they just wouldn''t anymore.' as "description",
    512 as "height";

select
    '/sqlpage_illustration_alien.webp' as "image",
    'SQLPage is easy' as "title",
    'SQLPage connects to your database, then it turns your SQL queries into nice websites.' as "description",
    512 as "height";

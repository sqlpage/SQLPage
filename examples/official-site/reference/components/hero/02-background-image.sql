/*
A hero with a background image
*/
select
    'hero' as "component",
    'SQLPage' as "title",
    'Documentation for the *SQLPage* low-code web application framework.' as "description_md",
    'https://upload.wikimedia.org/wikipedia/commons/thumb/e/e4/Lac_de_Zoug.jpg/1280px-Lac_de_Zoug.jpg' as "image",
    '/documentation.sql' as "link",
    'Read Documentation !' as "link_text";

select
    'Fast' as "title",
    'Pages load instantly, even on slow mobile networks.' as "description",
    'car' as "icon",
    'red' as "color",
    '/' as "link";

select
    'Beautiful' as "title",
    'Uses pre-defined components that look professional.' as "description",
    'eye' as "icon",
    'green' as "color",
    '/' as "link";

select
    'Easy' as "title",
    'You can teach yourself enough SQL to use [**SQLPage**](https://sql-page.com) in a weekend.' as "description_md",
    'sofa' as "icon",
    'blue' as "color",
    '/' as "link";

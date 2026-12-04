/*
Navigation links with text labels

Instead of using icons, you can apply text to the navigation links.
*/
select
    'pagination' as "component",
    'First' as "first_title",
    'Last' as "last_title",
    'Previous' as "previous_title",
    'Next' as "next_title",
    '/component.sql?component=pagination' as "first_link",
    TRUE as "first_disabled",
    '/component.sql?component=pagination' as "previous_link",
    TRUE as "previous_disabled",
    '/component.sql?component=pagination&page=2#example-5' as "next_link",
    '/component.sql?component=pagination&page=3#example-5' as "last_link";

select
    1 as "contents",
    '/component.sql?component=pagination&page=1' as "link",
    TRUE as "active";

select 2 as "contents", '/component.sql?component=pagination&page=2' as "link"
union all select 3, '/component.sql?component=pagination&page=3';

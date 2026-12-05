/*
Disabled navigation links

The following example implements navigation links that can be enabled or disabled as needed. Since a navigation link does not appear if no link is assigned to it, you must always assign a link to display it as disabled.
*/
select
    'pagination' as "component",
    '/component.sql?component=pagination' as "first_link",
    TRUE as "first_disabled",
    '/component.sql?component=pagination' as "previous_link",
    TRUE as "previous_disabled",
    '/component.sql?component=pagination&page=2#example-4' as "next_link",
    '/component.sql?component=pagination&page=3#example-4' as "last_link";

select
    1 as "contents",
    '/component.sql?component=pagination&page=1' as "link",
    TRUE as "active";

select 2 as "contents", '/component.sql?component=pagination&page=2' as "link"
union all select 3, '/component.sql?component=pagination&page=3';

/*
Outlined pagination links

The outline style adds a rectangular border to each navigation link.
*/
select
    'pagination' as "component",
    TRUE as "outline";

select
    1 as "contents",
    '/component.sql?component=pagination&page=1' as "link",
    TRUE as "active";

select 2 as "contents", '/component.sql?component=pagination&page=2' as "link"
union all select 3, '/component.sql?component=pagination&page=3';

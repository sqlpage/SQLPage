/*
Circular pagination links

The circle style adds a circular border to each navigation link.
*/
select
    'pagination' as "component",
    TRUE as "circle";

select
    1 as "contents",
    '/component.sql?component=pagination&page=1' as "link",
    TRUE as "active";

select 2 as "contents", '/component.sql?component=pagination&page=2' as "link"
union all select 3, '/component.sql?component=pagination&page=3';

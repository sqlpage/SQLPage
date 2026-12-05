/*
Basic page numbers

This is an extremely simple example of a pagination component that displays only the page numbers, with the first page being the current page.
*/
select 'pagination' as "component";

select
    1 as "contents",
    '/component.sql?component=pagination&page=1' as "link",
    TRUE as "active";

select 2 as "contents", '/component.sql?component=pagination&page=2' as "link"
union all select 3, '/component.sql?component=pagination&page=3';

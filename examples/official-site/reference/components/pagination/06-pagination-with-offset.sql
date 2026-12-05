/*
Pagination with an offset

If you have a large number of pages to display, you can use an offset to represent a group of pages.
*/
select
    'pagination' as "component",
    '/component.sql?component=pagination&page=1#example-6' as "first_link",
    '/component.sql?component=pagination&page=3#example-6' as "previous_link",
    '/component.sql?component=pagination&page=5#example-6' as "next_link",
    '/component.sql?component=pagination&page=99#example-6' as "last_link";

select 1 as "contents", '/component.sql?component=pagination&page=1' as "link"
union all select 2, '/component.sql?component=pagination&page=2'
union all select 3, '/component.sql?component=pagination&page=3';

select
    4 as "contents",
    '/component.sql?component=pagination&page=4' as "link",
    TRUE as "active";

select 5 as "contents", '/component.sql?component=pagination&page=5' as "link"
union all select 6, '/component.sql?component=pagination&page=6';

select TRUE as "offset";

select
    99 as "contents",
    '/component.sql?component=pagination&page=99' as "link";

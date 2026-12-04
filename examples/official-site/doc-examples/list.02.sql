/*
A clickable empty state

The empty state appears when the query after `select 'list' as component` returns no rows. `empty_link` makes that state clickable.
*/
select
    'list' as "component",
    'No items yet' as "empty_title",
    'This list is empty. Click here to create a new item !' as "empty_description",
    '/documentation.sql' as "empty_link";

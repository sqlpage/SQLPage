/*
A clickable empty state

The empty state appears when the query after `select 'list' as component` returns no rows. `empty_link` makes that state clickable.
*/
select 'list' as component, 'Your sample entry' as title, 'No entry yet' as empty_title,
    'Click to create your first entry.' as empty_description, '/examples/reference/entries.sql' as empty_link;
select name as title, '/examples/reference/entries.sql' as link from demo_entries where token = sqlpage.cookie('docs_entry');

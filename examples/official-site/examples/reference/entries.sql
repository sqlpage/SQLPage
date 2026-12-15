set token = sqlpage.cookie('docs_entry');
select 'form' as component, 'Your sample entry' as title, '/examples/reference/save-entry.sql' as action, 'Save entry' as validate;
select 'name' as name, 'Sample name' as label, true as required, 60 as maxlength,
    (select name from demo_entries where token = $token) as value;
select 'list' as component, 'Your saved entry' as title, 'No saved entry yet' as empty_title;
select name as title from demo_entries where token = $token;

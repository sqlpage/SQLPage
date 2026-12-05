/*
Search the component catalog

Try “chart” for a match or “spaceship” for an empty result.
*/
set search = coalesce($search, 'spaceship');

select 'form' as component, 'GET' as method, '/reference/components/table/08-friendly-empty-message.sql' as action, 'Search' as validate;
select 'search' as name, 'Component name' as label, $search as value;
select 'table' as component, 'No components match your search. Try chart.' as empty_description;
select name as Component from component where instr(name, lower($search)) > 0 order by name;

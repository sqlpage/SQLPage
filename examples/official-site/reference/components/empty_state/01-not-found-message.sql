/*
Search the component catalog

Try “chart” for a match or “spaceship” for an empty result.
*/
set search = coalesce($search, 'spaceship');

select 'form' as component, 'GET' as method, '/reference/components/empty_state/01-not-found-message.sql' as action, 'Search' as validate;
select 'search' as name, 'Component name' as label, $search as value;

select 'empty_state' as component, 'No results found' as title,
    'Try searching for chart or form.' as description, 'Search again' as link_text,
    '/reference/components/empty_state/01-not-found-message.sql?search=' as link, 'search' as link_icon
where not exists (select 1 from component where instr(name, lower($search)) > 0);
select 'list' as component, 'Matching components' as title where exists (select 1 from component where instr(name, lower($search)) > 0);
select name as title, '/component.sql?component=' || name as link from component where instr(name, lower($search)) > 0 order by name;

/*
Description of a link and selection of the current page

Follow a link to move through the library. The row whose position matches the selected section sets `active` to true and marks the current page.
*/
set current = min(3, max(1, coalesce(cast($section as integer), 3)));
select 'breadcrumb' as component;
with pages(position, name) as (values (1, 'Library'), (2, 'Articles'), (3, 'JSON in SQL'))
select name as title, position = cast($current as integer) as active,
    'Open ' || name as description,
    '/reference/components/breadcrumb/02-link-description-and-current-page.sql?section=' || position as link
from pages where position <= cast($current as integer) order by position;

select 'text' as component, 'Current section: ' || case cast($current as integer)
    when 1 then 'Library'
    when 2 then 'Articles'
    when 3 then 'JSON in SQL' end as contents;
select 'Go deeper in the library' as contents, '/reference/components/breadcrumb/02-link-description-and-current-page.sql?section=' || ($current + 1) as link where cast($current as integer) < 3;

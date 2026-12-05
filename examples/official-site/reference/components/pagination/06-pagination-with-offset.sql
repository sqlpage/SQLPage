/*
Pagination with an offset

Choose a page to see its component names. The query orders the catalog by name before taking a page.
*/
set example_url = '/reference/components/pagination/06-pagination-with-offset.sql';
set page_size = 1;
set last_page = (select (count(*) + $page_size - 1) / $page_size from component);
set page = min(cast($last_page as integer), max(1, coalesce(cast($page as integer), 1)));

select 'pagination' as component,
    $example_url || '?page=1' as first_link, cast($page as integer) = 1 as first_disabled,
    $example_url || '?page=' || max(1, $page - 1) as previous_link, cast($page as integer) = 1 as previous_disabled,
    $example_url || '?page=' || min(cast($last_page as integer), $page + 1) as next_link, $page = $last_page as next_disabled,
    $example_url || '?page=' || $last_page as last_link, $page = $last_page as last_disabled;
with recursive pages(n) as (
    select 1 union all select n + 1 from pages where n < cast($last_page as integer)
)
select n as contents, $example_url || '?page=' || n as link, n = cast($page as integer) as active,
    n > 1 and n < cast($last_page as integer) and abs(n - $page) = 2 as offset
from pages
where n in (1, cast($last_page as integer)) or abs(n - $page) <= 2 order by n;

select 'table' as component;
select name as Component from component order by name
limit cast($page_size as integer) offset (($page - 1) * $page_size);

/*
Show a not-found message

This example shows how to create a 404-style "Not Found" empty state with
 - a prominent header displaying "404",
 - a helpful description suggesting to adjust search parameters, and
 - a "Search again" button with a search icon that links back to the search page.
*/
select
    'empty_state' as "component",
    'No results found' as "title",
    '404' as "header",
    'Try adjusting your search or filter to find what you''re looking for.' as "description",
    'Search again' as "link_text",
    'search' as "link_icon",
    '#not-found' as "link",
    'not-found' as "id";

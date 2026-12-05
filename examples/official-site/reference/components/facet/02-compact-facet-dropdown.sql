/*
A compact facet selector

Compact mode displays the facet choices in a dropdown.
*/
select 'table' as "component";

select 'USS Enterprise (NCC-1701)' as "name", 'Constitution' as "class"
union all select 'USS Defiant (NCC-1764)', 'Constitution'
union all select 'USS Exeter (NCC-1672)', 'Constitution';

select
    'facet' as "component",
    'Classes' as "description",
    '/component.sql?component=facet' as "all_link",
    'All' as "all_title",
    FALSE as "all_active",
    TRUE as "compact",
    'Select a spaceship class' as "dropdown_title",
    'Constitution' as "selected_facet";

select
    'Constitution' as "title",
    '/component.sql?component=facet&class=Constitution' as "link",
    TRUE as "active";

select
    'Galaxy' as "title",
    '/component.sql?component=facet&class=Galaxy' as "link";

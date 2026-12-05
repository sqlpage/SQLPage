/*
A category selector with an All link

A category selector with an All link. In an application, use the selected `class` URL parameter to filter the displayed data.
*/
select 'table' as "component";

select 'USS Enterprise (NCC-1701)' as "name", 'Constitution' as "class"
union all select 'USS Exeter (NCC-1672)', 'Galaxy'
union all select 'USS Exeter (NCC-1672)', 'Constitution';

select
    'facet' as "component",
    'Classes' as "description",
    '/component.sql?component=facet' as "all_link",
    'All' as "all_title",
    FALSE as "all_active";

select
    'Constitution' as "title",
    '/component.sql?component=facet&class=Constitution' as "link",
    TRUE as "active";

select
    'Galaxy' as "title",
    '/component.sql?component=facet&class=Galaxy' as "link";

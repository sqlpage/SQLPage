/*
Basic usage of the breadcrumb component
*/
select 'breadcrumb' as "component";

select 'Home' as "title", '/' as "link"
union all select 'Components', '/documentation.sql'
union all select 'Breadcrumb', '/component.sql?component=breadcrumb';

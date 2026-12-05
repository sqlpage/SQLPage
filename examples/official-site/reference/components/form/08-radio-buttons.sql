/*
Radio buttons

The catalog supplies the radio options. Each radio has the same field name and a different value. Submit to open the selected component reference.
*/
select
    'form' as "component",
    '/component.sql' as "action",
    'GET' as "method";

select 'component' as name, 'radio' as type, name as value, name as label,
    catalog_summary as description, name = 'map' as checked
from component where name in ('form', 'map', 'chart') order by name;

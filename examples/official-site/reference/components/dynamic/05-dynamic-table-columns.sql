/*
Dynamic tables

Choose All columns or Hide Admin. The query groups roles by person and turns them into JSON keys. Those keys become the table headers.
*/
select 'button' as component;
select 'All columns' as title, '/reference/components/dynamic/05-dynamic-table-columns.sql' as link;
select 'Hide Admin' as title, '/reference/components/dynamic/05-dynamic-table-columns.sql?hide=Admin' as link;

select 'table' as component;
with facts(person, role, quantity) as (values ('Alice', 'Editor', 1), ('Alice', 'Admin', 0), ('Ben', 'Editor', 0), ('Ben', 'Admin', 1))
select 'dynamic' as component, json_patch(json_object('Member', person),
    json_group_object(role, quantity order by role)) as properties
from facts where $hide is null or role <> $hide group by person order by person;

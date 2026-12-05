/*
Dynamic column names in a table

Choose which products to display. The query groups sales by store and uses the product names as JSON keys. Those keys become the table headers.

Databases [offer utilities to generate JSON objects from query results](/blog.sql?post=JSON%20in%20SQL%3A%20A%20Comprehensive%20Guide)
 - In PostgreSQL, you can use the [`json_build_object`](https://www.postgresql.org/docs/current/functions-json.html#FUNCTIONS-JSON-PROCESSING)
function for a fixed number of columns, or [`json_object_agg`](https://www.postgresql.org/docs/current/functions-aggregate.html#FUNCTIONS-AGGREGATE) for a dynamic number of columns.
 - In SQLite, you can use the [`json_object`](https://www.sqlite.org/json1.html) function for a fixed number of columns,
or the `json_group_object` function for a dynamic number of columns.
 - In MySQL, you can use the [`JSON_OBJECT`](https://dev.mysql.com/doc/refman/8.0/en/json-creation-functions.html#function_json-object) function for a fixed number of columns,
or the [`JSON_OBJECTAGG`](https://dev.mysql.com/doc/refman/8.4/en/aggregate-functions.html#function_json-objectagg) function for a dynamic number of columns.
 - In Microsoft SQL Server, you can use the [`FOR JSON PATH`](https://docs.microsoft.com/en-us/sql/relational-databases/json/format-query-results-as-json-with-for-json-sql-server?view=sql-server-ver15) clause.
*/
select 'button' as component;
select 'All columns' as title, '/reference/components/table/10-dynamic-column-names.sql' as link;
select 'Hide Tea' as title, '/reference/components/table/10-dynamic-column-names.sql?hide=Tea' as link;

select 'table' as component;
with facts(store, item, quantity) as (values ('Madrid', 'Coffee', 12), ('Madrid', 'Tea', 7), ('Paris', 'Coffee', 5), ('Paris', 'Tea', 14))
select 'dynamic' as component, json_patch(json_object('Store', store),
    json_group_object(item, quantity order by item)) as properties
from facts where $hide is null or item <> $hide group by store order by store;

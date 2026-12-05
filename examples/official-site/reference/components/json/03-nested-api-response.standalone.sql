/*
Create a complex API endpoint

Open the demo to see a single object with a `customers` array. The database builds the nested JSON value.

Use `json_group_array` on SQLite, `json_agg` on PostgreSQL, `JSON_ARRAYAGG` on MySQL or `FOR JSON PATH` on SQL Server to aggregate rows.
*/
select 'json' as component, json_object('customers',
    json_group_array(json_object('id', id, 'name', name, 'plan', plan) order by id)) as contents
from customers;

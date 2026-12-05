/*
Send one JSON object per row

Open the demo for all customers, or [request customer 2](/reference/components/json/02-one-json-object-per-row.standalone.sql?id=2). Each matching row becomes one line. An unknown ID produces an empty body.
*/
select 'json' as component, 'jsonlines' as type;
select id, name, plan from customers
where $id is null or id = cast($id as integer) order by id;

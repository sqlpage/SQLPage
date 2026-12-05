/*
A sortable table with a colored footer showing the average value of its entries
*/
select 'table' as component, true as sort;
with people(name, height) as (values ('Rudolph Lingens', 190), ('Jane Doe', 150), ('John Doe', 200))
select name as Person, height as Height, false as _sqlpage_footer, null as _sqlpage_color from people
union all
select 'Average', avg(height), true, 'green' from people;

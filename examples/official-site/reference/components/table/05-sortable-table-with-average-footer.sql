/*
A sortable table with a colored footer showing the average value of its entries
*/
select
    'table' as "component",
    TRUE as "sort";

select 'Rudolph Lingens' as "Person", 190 as "Height"
union all select 'Jane Doe', 150
union all select 'John Doe', 200;

select
    TRUE as "_sqlpage_footer",
    'green' as "_sqlpage_color",
    'Average' as "Person",
    180 as "Height";

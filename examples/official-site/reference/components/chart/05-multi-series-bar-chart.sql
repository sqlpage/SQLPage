/*
A bar chart with multiple series
*/
select
    'chart' as "component",
    'Expenses' as "title",
    'bar' as "type",
    TRUE as "stacked",
    TRUE as "toolbar",
    FALSE as "show_legend",
    10 as "ystep";

select 'Marketing' as "series", 2021 as "x", 35 as "value"
union all select 'Marketing', 2022, 15
union all select 'Human resources', 2021, 30
union all select 'Human resources', 2022, 55;

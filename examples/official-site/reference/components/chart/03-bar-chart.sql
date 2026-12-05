/*
A basic bar chart
*/
select
    'chart' as "component",
    'bar' as "type",
    'Quarterly Results' as "title",
    TRUE as "horizontal",
    TRUE as "labels";

select 'Tom' as "label", 35 as "value"
union all select 'Olive', 15;

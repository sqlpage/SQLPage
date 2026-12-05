/*
A pie chart
*/
select
    'chart' as "component",
    'Answers' as "title",
    'pie' as "type",
    TRUE as "labels";

select 'Yes' as "label", 65 as "value"
union all select 'No', 35;

/*
A pie chart whose rows choose their own slice colors
*/
select
    'chart' as "component",
    'Support tickets' as "title",
    'pie' as "type",
    TRUE as "labels";

select 'Resolved' as "label", 72 as "value", 'green' as "color"
union all select 'In progress', 21, 'yellow'
union all select 'Overdue', 7, 'red';

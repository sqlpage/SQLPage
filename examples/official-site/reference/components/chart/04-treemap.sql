/*
A treemap chart

A TreeMap Chart allows you to display hierarchical data in a nested layout. This is useful for  visualizing the proportion of each part to the whole.
*/
select
    'chart' as "component",
    'treemap' as "type",
    'Quarterly Results By Region (in k$)' as "title",
    TRUE as "labels";

select 'North America' as "series", 'United States' as "label", 35 as "value"
union all select 'North America', 'Canada', 15
union all select 'Europe', 'France', 30
union all select 'Europe', 'Germany', 55
union all select 'Asia', 'China', 20
union all select 'Asia', 'Japan', 10;

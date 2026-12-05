/*
An area chart with a time axis

Set the top-level property `time` to plot timestamps. The chart formats ISO datetimes and adjusts the x-axis ticks automatically.
*/
select
    'chart' as "component",
    'Quarterly Revenue' as "title",
    'area' as "type",
    'blue-lt' as "color",
    5 as "marker",
    TRUE as "time";

select '2022-01-01T00:00:00Z' as "x", 15 as "y"
union all select '2022-04-01T00:00:00Z', 46
union all select '2022-07-01T00:00:00Z', 23
union all select '2022-10-01T00:00:00Z', 70
union all select '2023-01-01T00:00:00Z', 35
union all select '2023-04-01T00:00:00Z', 106
union all select '2023-07-01T00:00:00Z', 53;

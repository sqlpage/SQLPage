/*
A stacked area chart

A stacked area chart, showing how each series contributes to a total.
The `stacked` property also works with the `line` and `bar` chart types.

Series are aligned on their `x` values, and a series that has no value for a given `x` counts as zero there:
below, the graphics card draws no power outside of the render.
If a missing value does not mean zero in your data, make all the series share the same `x` values,
for instance by rounding timestamps to a common interval.
*/
select
    'chart' as "component",
    'Power draw' as "title",
    'area' as "type",
    TRUE as "stacked",
    TRUE as "time",
    'watts' as "ytitle",
    'blue' as "color",
    'teal' as "color",
    4 as "marker";

select 'CPU' as "series", '2024-03-01T10:00:00Z' as "x", 45 as "value"
union all select 'CPU', '2024-03-01T10:15:00Z', 52
union all select 'CPU', '2024-03-01T10:30:00Z', 48
union all select 'CPU', '2024-03-01T10:45:00Z', 44
union all select 'GPU', '2024-03-01T10:15:00Z', 120
union all select 'GPU', '2024-03-01T10:30:00Z', 140;

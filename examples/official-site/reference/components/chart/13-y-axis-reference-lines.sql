/*
Reference lines

A row with a `yline` is not plotted as a data point, but drawn as a line across
the whole chart, at that value of the y axis. Use it for the limit that the data
should be read against: a disk quota, an alarm threshold, a service level
objective. Add `yline_end` to make it a band instead of a line.

Reference lines are rows, so they come from a query like everything else,
and a chart can have as many of them as the query returns:

```sql
select 'chart' as component, 'CPU temperature' as title, true as time, 100 as ymax;
select celsius as yline, name as label, color as color from thresholds;
select measured_at as x, celsius as y from readings order by measured_at;
```

They are drawn as annotations rather than as an extra series, so they are not
added to the total of a `stacked` chart, and are not filled in an `area` chart.

A line outside of the y axis is not drawn, and does not stretch the axis to fit,
so set `ymax` when the limit is above the data.
*/
select
    'chart' as "component",
    'CPU temperature' as "title",
    'line' as "type",
    TRUE as "time",
    '°C' as "ytitle",
    100 as "ymax",
    'azure' as "color",
    4 as "marker";

with thresholds(name, low, high, color) as (values ('target', 70, null, 'green'), ('throttling', 90, 100, 'red'))
select low as yline, high as yline_end, name as label, color from thresholds;
select measured_at as x, temperature as y from demo_readings order by measured_at;

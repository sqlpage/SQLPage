/*
Reference lines follow their axis

A reference belongs to the column it is written in, not to a direction on the
screen. `yline` always marks a value of `y`, and `xline` a position on `x`,
whichever way round the chart is drawn. A `horizontal` bar chart runs its y axis
from left to right, so a `yline` is drawn down the chart and an `xline` picks out
one of the bars.

```sql
select 'chart' as component, 'bar' as type, true as horizontal, 100 as ymax;
select 90 as yline, 'full' as label, 'red' as color;
select 'db-1' as xline, 'watched' as label, 'purple' as color;
select host as x, percent_used as y from disks order by percent_used;
```

A `pie` has no axes and ignores reference lines, and on a `heatmap`, whose y axis
holds the names of the series, only `xline` has a meaning.
*/
select
    'chart' as "component",
    'Disk usage' as "title",
    'bar' as "type",
    TRUE as "horizontal",
    100 as "ymax",
    'azure' as "color",
    TRUE as "labels";

select 90 as yline, 'full' as label, 'red' as color;
select 'db-1' as xline, 'watched' as label, 'purple' as color;
with disks(host, used_gb, capacity_gb) as (values ('backup-1', 82, 200), ('web-2', 63, 100),
    ('db-1', 440, 500), ('web-1', 48, 50))
select host as x, round(100.0 * used_gb / capacity_gb) as y from disks order by y;

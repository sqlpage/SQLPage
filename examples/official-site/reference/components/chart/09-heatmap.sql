/*
Heatmaps

Set `type` to `heatmap` on the chart row.

The data format follows the [apexcharts heatmap format](https://apexcharts.com/angular-chart-demos/heatmap-charts/basic/),
where each series is represented as a line in the chart:
 - The `x` property of each item will be used as the x-axis value.
 - The `series` property of each item will be used as the y-axis value.
 - The `y` property of each item will be used as the value to display in the heatmap

The `color` property sets the color of each series separately, in order.
*/
select
    'chart' as "component",
    'Survey Results' as "title",
    'heatmap' as "type",
    'Database management system' as "ytitle",
    'Year' as "xtitle",
    'purple' as "color",
    'purple' as "color",
    'purple' as "color";

select 'PostgreSQL' as "series", '2000' as "x", 48 as "y"
union all select 'SQLite', '2000', 44
union all select 'MySQL', '2000', 78
union all select 'PostgreSQL', '2010', 65
union all select 'SQLite', '2010', 62
union all select 'MySQL', '2010', 83
union all select 'PostgreSQL', '2020', 73
union all select 'SQLite', '2020', 38
union all select 'MySQL', '2020', 87;

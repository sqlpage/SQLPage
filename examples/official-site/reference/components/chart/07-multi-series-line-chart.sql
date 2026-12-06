/*
A line chart with multiple series

A line chart with multiple series. One of the most common types of charts, often used to show trends over time.
Also demonstrates the use of the `toolbar` attribute to allow the user to download the graph as an image or the data as a CSV file.
*/
select
    'chart' as "component",
    'Revenue' as "title",
    0 as "ymin",
    TRUE as "toolbar";

select 'Chicago Store' as "series", 2021 as "x", 35 as "value"
union all select 'Chicago Store', 2022, 15
union all select 'Chicago Store', 2023, 45
union all select 'New York Store', 2021, 30
union all select 'New York Store', 2022, 55
union all select 'New York Store', 2023, 19;

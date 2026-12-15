/*
A scatter plot with multiple custom options
*/
select
    'chart' as "component",
    'Gross domestic product and its growth' as "title",
    'scatter' as "type",
    'Growth Rate' as "xtitle",
    'GDP (Trillions USD)' as "ytitle",
    500 as "height",
    8 as "marker",
    0 as "xmin",
    10 as "xmax",
    0 as "ymin",
    25 as "ymax",
    5 as "yticks";

select 'Brazil' as "series", 2.5 as "x", 2 as "y"
union all select 'China', 6.5, 14
union all select 'United States', 2.3, 21
union all select 'France', 1.5, 3
union all select 'South Africa', 0.9, 0.3;

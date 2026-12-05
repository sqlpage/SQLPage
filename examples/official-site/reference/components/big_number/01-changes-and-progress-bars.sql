/*
Big numbers with change indicators and progress bars
*/
select 'big_number' as "component";

select
    'Sales' as "title",
    75 as "value",
    '%' as "unit",
    '#sales_dashboard' as "title_link",
    TRUE as "title_link_new_tab",
    '#sales_details' as "value_link",
    FALSE as "value_link_new_tab",
    'Conversion rate' as "description",
    9 as "change_percent",
    75 as "progress_percent",
    'blue' as "progress_color";

select
    'Revenue' as "title",
    '4,300' as "value",
    '$' as "unit",
    'Year on year' as "description",
    -8 as "change_percent";

/*
Big numbers with dropdowns and customized layout
*/
select
    'big_number' as "component",
    3 as "columns",
    'colorfull_dashboard' as "id";

select
    'Users' as "title",
    '1,234' as "value",
    'red' as "color",
    '#users' as "title_link",
    FALSE as "title_link_new_tab",
    '#users_details' as "value_link",
    TRUE as "value_link_new_tab";

select
    'Orders' as "title",
    56 as "value",
    'green' as "color",
    '#orders' as "title_link",
    TRUE as "title_link_new_tab";

select
    'Revenue' as "title",
    '9,876' as "value",
    '€' as "unit",
    'blue' as "color",
    -7 as "change_percent",
    JSON('{"label":"This week","link":"?days=7&component=big_number#colorfull_dashboard"}') as "dropdown_item",
    JSON('{"label":"This month","link":"?days=30&component=big_number#colorfull_dashboard"}') as "dropdown_item",
    JSON('{"label":"This quarter","link":"?days=90&component=big_number#colorfull_dashboard"}') as "dropdown_item";

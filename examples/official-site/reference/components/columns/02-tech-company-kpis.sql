/*
Tech Company KPIs Display
*/
select
    'columns' as "component";

select
    'Monthly Active Users' as "title",
    '10k' as "value",
    'blue' as "value_color",
    4 as "size",
    'Total active users this month, showcasing user engagement.' as "description",
    JSON('[{"icon":"target","description":"Target: 12,000"}]') as "item",
    '#' as "link",
    'User Activity Overview' as "button_text",
    'info' as "button_color";

select
    'Revenue' as "title",
    '$49k' as "value",
    'blue' as "value_color",
    4 as "size",
    'Total revenue generated this month, indicating financial performance.' as "description",
    JSON('[{"icon":"trending-down","color":"red","description":"down from $51k last month"}]') as "item",
    '#' as "link",
    'Financial Dashboard' as "button_text",
    'info' as "button_color";

select
    'Customer Satisfaction' as "title",
    '94%' as "value",
    'blue' as "value_color",
    4 as "size",
    'Percentage of satisfied customers, reflecting service quality.' as "description",
    JSON('[{"icon":"trending-up","color":"green","description":"+ 2% this month"}]') as "item",
    '#' as "link",
    'Open Google Ratings' as "button_text",
    'info' as "button_color";

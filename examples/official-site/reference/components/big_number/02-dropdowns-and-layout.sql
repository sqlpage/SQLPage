/*
Choose a revenue period

The period ends on the most recent sample order. Choose a week, month or quarter to recalculate revenue and compare it with the preceding period of the same length.
*/
set days = case cast($days as integer) when 30 then 30 when 90 then 90 else 7 end;
select 'big_number' as component, 3 as columns;
select 'Customers' as title, count(*) as value from customers;
select 'Orders' as title, count(*) as value from demo_orders;
with periods as (
    select ordered_on, amount, max(ordered_on) over () as last_order from demo_orders
), revenue as (
    select sum(amount) filter (where ordered_on > date(last_order, '-' || $days || ' days')) as current_total,
        sum(amount) filter (where ordered_on <= date(last_order, '-' || $days || ' days')) as previous_total
    from periods where ordered_on > date(last_order, '-' || (2 * $days) || ' days')
)
select 'Revenue' as title, current_total as value,
    round(100.0 * (current_total - previous_total) / nullif(previous_total, 0)) as change_percent, '$' as unit,
    'Last ' || $days || ' days of sample orders' as description,
    json_object('label', 'This week', 'link', '/reference/components/big_number/02-dropdowns-and-layout.sql?days=7') as dropdown_item,
    json_object('label', 'This month', 'link', '/reference/components/big_number/02-dropdowns-and-layout.sql?days=30') as dropdown_item,
    json_object('label', 'This quarter', 'link', '/reference/components/big_number/02-dropdowns-and-layout.sql?days=90') as dropdown_item
from demo_orders
where ordered_on > date((select max(ordered_on) from revenue;

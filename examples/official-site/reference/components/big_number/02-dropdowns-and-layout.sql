/*
Choose a revenue period

The period ends on the most recent sample order. Choose a week, month or quarter to recalculate revenue and compare it with the preceding period of the same length.
*/
set days = case cast($days as integer) when 30 then 30 when 90 then 90 else 7 end;
select 'big_number' as component, 3 as columns;
select 'Customers' as title, count(*) as value from customers;
select 'Orders' as title, count(*) as value from demo_orders;
set latest = (select max(ordered_on) from demo_orders);
set period_start = date($latest, '-' || $days || ' days');
with choices(days, label) as (values (7, 'This week'), (30, 'This month'), (90, 'This quarter')),
revenue as (
    select sum(case when ordered_on > $period_start then amount end) as current_total,
        sum(case when ordered_on <= $period_start then amount end) as previous_total
    from demo_orders where ordered_on > date($period_start, '-' || $days || ' days')
)
select 'Revenue' as title, current_total as value,
    round(100.0 * (current_total - previous_total) / nullif(previous_total, 0)) as change_percent, '$' as unit,
    'Last ' || $days || ' days of sample orders' as description,
    json((select json_group_array(json_object(
        'label', label,
        'link', '/reference/components/big_number/02-dropdowns-and-layout.sql?days=' || days,
        'active', json(iif(days = cast($days as integer), 'true', 'false'))
    ) order by days = cast($days as integer) desc, days) from choices)) as dropdown_item
from revenue;

/*
Tech Company KPIs Display
*/
select 'columns' as component;
select 'Active customers' as title, count(*) as value, 4 as size,
    'Customers on an active plan' as description from customers where status = 'Active';
select 'Revenue' as title, '$' || sum(amount) as value, 4 as size,
    'Total sample order revenue' as description from demo_orders;
select 'Customer satisfaction' as title, round(100.0 * avg(satisfied)) || '%' as value, 4 as size,
    'Share of positive responses' as description from customer_feedback;

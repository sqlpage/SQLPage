/*
An example of servers tracking component
*/
select
    'tracking' as "component",
    'Servers status' as "title",
    '60% are running' as "information",
    'Status of all **currently running servers**' as "description_md",
    'top' as "placement",
    4 as "width";

select 'success' as "color", 'operational' as "title"
union all select 'success', 'operational'
union all select 'success', 'operational'
union all select 'danger', 'Downtime';

select 'No data' as "title";

select 'success' as "color", 'operational' as "title"
union all select 'warning', 'Big load'
union all select 'success', 'operational';

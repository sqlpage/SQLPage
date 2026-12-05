/*
Big numbers with change indicators and progress bars
*/
select 'big_number' as "component";

select 'Resolved tickets' as title, count(*) as value, 'Goal: 50 tickets' as description,
    round(100.0 * count(*) / 50) as progress_percent, 'blue' as progress_color
from tickets;

with daily as (
    select date(resolved_at) as day, count(*) as total from tickets group by day
), changes as (
    select day, total, lag(total) over (order by day) as previous from daily
)
select 'Latest daily resolutions' as title, total as value, day as description,
    round(100.0 * (total - previous) / nullif(previous, 0)) as change_percent
from changes order by day desc limit 1;

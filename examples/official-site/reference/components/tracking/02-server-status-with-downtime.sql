/*
Track server latency against a target

Each segment represents a measurement. Hover over it to see the timestamp and response time. The percentage uses the same 200 ms threshold as the colors.
*/
select 'tracking' as component, 'Server status' as title,
    round(100.0 * avg(latency_ms < 200)) || '% within latency target' as information,
    'Sample checks with a 200 ms target' as description_md from demo_readings;
select measured_at || ': ' || latency_ms || ' ms' as title,
    case when latency_ms < 200 then 'success' else 'danger' end as color
from demo_readings order by measured_at;

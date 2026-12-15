/*
Marking events

`xline` is the counterpart of `yline`: it marks a position on the x axis instead
of a value on the y axis. On its own it marks a moment, like a deployment.
With `xline_end`, it covers everything in between, like an incident or a
maintenance window. [Show events since noon](/reference/components/chart/14-x-axis-event-markers.sql?since=2024-05-01T12%3A00%3A00Z) to see the earlier annotations disappear. A single query can draw a whole log of events:

```sql
select started_at as xline, ended_at as xline_end, summary as label,
    case severity when 'outage' then 'red' else 'orange' end as color
from incidents where started_at > $since;
```

When `time` is set, an `xline` is a date or a timestamp, written like the `x` of
a data point. On a chart with text labels on the x axis, it is one of those labels.
*/
select
    'chart' as "component",
    'Request latency' as "title",
    'area' as "type",
    TRUE as "time",
    'ms' as "ytitle",
    'blue-lt' as "color",
    3 as "marker";

with events(started, ended, summary, severity) as (values
    ('2024-05-01T10:00:00Z', null, 'deploy', 'info'),
    ('2024-05-01T11:30:00Z', '2024-05-01T13:00:00Z', 'incident', 'outage'))
select started as xline, ended as xline_end, summary as label,
    case severity when 'outage' then 'red' else 'green' end as color
from events where started >= coalesce($since, '2024-05-01') order by started;
select measured_at as x, latency_ms as y from demo_readings order by measured_at;

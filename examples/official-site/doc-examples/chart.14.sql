/*
Marking events

`xline` is the counterpart of `yline`: it marks a position on the x axis instead
of a value on the y axis. On its own it marks a moment, like a deployment.
With `xline_end`, it covers everything in between, like an incident or a
maintenance window. A single query can draw a whole log of them:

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

select
    '2024-05-01T10:00:00Z' as "xline",
    'deploy' as "label",
    'green' as "color";

select
    '2024-05-01T11:30:00Z' as "xline",
    '2024-05-01T13:00:00Z' as "xline_end",
    'incident' as "label",
    'red' as "color";

select '2024-05-01T08:00:00Z' as "x", 120 as "y"
union all select '2024-05-01T09:00:00Z', 134
union all select '2024-05-01T10:00:00Z', 128
union all select '2024-05-01T11:00:00Z', 141
union all select '2024-05-01T12:00:00Z', 512
union all select '2024-05-01T13:00:00Z', 470
union all select '2024-05-01T14:00:00Z', 156
union all select '2024-05-01T15:00:00Z', 133;

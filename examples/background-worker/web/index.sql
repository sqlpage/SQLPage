select 'form' as component, 'Compare request times' as title,
       'queue.sql' as action, 'Queue comparison' as validate;

select 'select' as type, 'experiment' as name, 'Experiment' as label,
       json_group_array(json_object('label', name, 'value', name)) as options
from experiments;

select 'table' as component, 'Saved comparisons' as title,
       'Queue an experiment to get a job number.' as empty_description;

select id as "Job", experiment as "Experiment",
       case when total is null then 'Pending' else 'Done' end as "Status",
       round(abs((select avg(value) from json_each(control_ms))
               - (select avg(value) from json_each(variant_ms))), 2) as "Mean gap (ms)",
       extreme || ' of ' || total as "Assignments with at least this gap"
from comparisons
order by id desc;

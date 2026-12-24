-- Only the experiment name comes from the form. Freeze both samples together.
insert into comparisons (experiment, control_ms, variant_ms)
select name, control_ms, variant_ms
from experiments
where name = :experiment
on conflict (experiment, control_ms, variant_ms) do nothing;

select 'redirect' as component, '/' as link;

/*
A progress indicator with custom color, auto-generated step numbers, icons, and description tooltips

Follow a link to see how the current location changes.
*/
set current = min(5, max(1, coalesce(cast($step as integer), 4)));
select 'steps' as component, true as counter, 'purple' as color;
with pages(position, name) as (values (1, 'Registration'), (2, 'Confirm email'), (3, 'Verify ID'), (4, 'Approval'), (5, 'Create account'))
select name as title, position = cast($current as integer) as active,
    '/reference/components/steps/02-numbered-progress-with-icons.sql?step=' || position as link, case position when 1 then 'forms' when 2 then 'mail' when 3 then 'user' when 4 then 'eye-check' else 'check' end as icon, 'Go to ' || name as description
from pages order by position;

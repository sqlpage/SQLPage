/*
Online store checkout steps

Follow a link to see how the current location changes.
*/
set current = min(4, max(1, coalesce(cast($step as integer), 3)));
select 'steps' as component;
with pages(position, name) as (values (1, 'Shopping'), (2, 'Store pickup'), (3, 'Payment'), (4, 'Review order'))
select name as title, position = cast($current as integer) as active,
    '/reference/components/steps/01-online-checkout-steps.sql?step=' || position as link
from pages order by position;

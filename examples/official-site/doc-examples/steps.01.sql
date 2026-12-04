/*
Online store checkout steps
*/
select 'steps' as "component";

select 'Shopping' as "title"
union all select 'Store pickup';

select
    'Payment' as "title",
    TRUE as "active";

select 'Review & Order' as "title";

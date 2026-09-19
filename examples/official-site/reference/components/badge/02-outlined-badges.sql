/*
Outlined status badges
*/
select 'badge' as component, true as outline;
select 'In progress' as title, 'blue' as color
union all select 'Done', 'green'
union all select 'Blocked', 'red';

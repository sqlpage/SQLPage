/*
A list of buttons aligned in the center
*/
select
    'button' as "component",
    'center' as "justify";

select '#' as "link", 'light' as "color", 'Light' as "title"
union all select '#', 'success', 'Success'
union all select '#', 'info', 'Info'
union all select '#', 'dark', 'Dark'
union all select '#', 'warning', 'Warning'
union all select '#', 'danger', 'Narrow';

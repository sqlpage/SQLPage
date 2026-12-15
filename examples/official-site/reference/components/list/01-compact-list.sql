/*
A basic compact list
*/
select
    'list' as "component",
    TRUE as "compact",
    'SQLPage lists are...' as "title";

select 'Beautiful' as "title"
union all select 'Useful'
union all select 'Versatile';

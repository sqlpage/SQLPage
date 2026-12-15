/*
A basic timeline with just names and dates
*/
select
    'timeline' as "component",
    TRUE as "simple";

select 'New message from Elon Musk' as "title", '13:00' as "date"
union all select 'Jeff Bezos assigned task "work more" to you.', 'yesterday, 16:35';

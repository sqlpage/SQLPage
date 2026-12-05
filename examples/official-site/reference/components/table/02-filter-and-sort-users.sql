/*
A table of users with filtering and sorting
*/
select
    'table' as "component",
    TRUE as "sort",
    TRUE as "search",
    'Filter by name' as "search_placeholder";

select 'Ophir' as "First Name", 'Lojkine' as "Last Name", 'lovasoa' as "Pseudonym"
union all select 'Linus', 'Torvalds', 'torvalds';

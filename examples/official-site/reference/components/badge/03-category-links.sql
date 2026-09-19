/*
Colored category links

Each badge links to a location on the page.
*/
select 'badge' as component, 'lg' as size, true as pill;
select 'Fantasy' as title, 'orange' as color, '#example-1' as link
union all select 'Horror', 'red', '#example-1'
union all select 'Science fiction', 'blue', '#example-1';

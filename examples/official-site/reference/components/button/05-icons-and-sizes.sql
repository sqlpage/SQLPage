/*
Buttons with icons and different sizes
*/
select
    'button' as "component",
    'lg' as "size";

select '#' as "link", 'azure' as "outline", 'Edit' as "title", 'edit' as "icon"
union all select '#', 'danger', 'Delete', 'trash';

/*
A row of square buttons with spacing in between
*/
select
    'button' as "component",
    'square' as "shape";

select
    '#' as "link",
    'green' as "color",
    'Save' as "title",
    'device-floppy' as "icon";

select
    '#' as "link",
    'Cancel' as "title",
    TRUE as "space_after",
    'This will delete your draft' as "tooltip";

select
    '#' as "link",
    'indigo' as "outline",
    'Preview' as "title",
    'corner-down-right' as "icon_after",
    'View temporary draft' as "tooltip";

/*
A modal with a colored header

A modal with a colored header, opened by a button. The header uses the color and a contrasting foreground; the body stays in the normal text color.
*/
select
    'modal' as "component",
    'colored_modal' as "id",
    'Saved' as "title",
    'green' as "color",
    'Close' as "close";

select
    'The header uses the chosen color.' as "contents_md";

select 'button' as "component";

select
    'Open a colored modal' as "title",
    '#colored_modal' as "link";

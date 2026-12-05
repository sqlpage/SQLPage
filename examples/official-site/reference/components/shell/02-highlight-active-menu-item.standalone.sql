/*
Highlight an active menu item

This example shows how to set menu items as active in the navigation, so that they are highlighted in the nav bar.

In this example you can see that two menu items are created, "Home" and "About" and the "Home" tab is marked as active.
*/
select
    'shell' as "component",
    'SQLPage: SQL websites' as "title",
    'database' as "icon",
    '/' as "link",
    JSON('{"title":"Home","active":true}') as "menu_item",
    JSON('{"title":"About"}') as "menu_item";

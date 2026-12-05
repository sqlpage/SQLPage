/*
This example shows a more sophisticated set of tabs. The tabs are centered, the active tab has a different color, and all the tabs have a custom link and icon
*/
select
    'tab' as "component",
    TRUE as "center";

select
    'Hero' as "title",
    '/component.sql?component=hero#component' as "link",
    'home' as "icon",
    'The hero component is a full-width banner with a title and an image.' as "description";

select
    'Tab' as "title",
    '/component.sql?component=tab#component' as "link",
    'user' as "icon",
    'purple' as "color";

select
    'Card' as "title",
    '/component.sql?component=card#component' as "link",
    'credit-card' as "icon";

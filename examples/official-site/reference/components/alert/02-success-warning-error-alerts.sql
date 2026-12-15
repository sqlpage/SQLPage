/*
A list of notifications
*/
select
    'alert' as "component",
    'Success' as "title",
    'Item successfully added to your cart.' as "description",
    'check' as "icon",
    'green' as "color";

select
    'alert' as "component",
    'Warning' as "title",
    'Your cart is almost full.' as "description",
    'alert-triangle' as "icon",
    'yellow' as "color";

select
    'alert' as "component",
    'Error' as "title",
    'Your cart is full.' as "description",
    'alert-circle' as "icon",
    'red' as "color";

/*
Choose a notification position

A notification placed at the bottom center of the screen instead of the default top end.
*/
select
    'toast' as "component",
    'toast-bottom-center' as "id",
    'bottom-notification' as "trigger",
    'Download ready' as "title",
    'Your export is ready.' as "description",
    'bottom-center' as "position",
    0 as "duration";

select
    'button' as "component";

select
    'Show bottom notification' as "title",
    '#bottom-notification' as "link";

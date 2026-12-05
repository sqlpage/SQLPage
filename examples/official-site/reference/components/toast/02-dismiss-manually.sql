/*
Dismiss manually

A persistent error notification that disables automatic dismissal and requires the user to activate its close button.
*/
select
    'toast' as "component",
    'toast-dismissible' as "id",
    'persistent-error' as "trigger",
    'Could not save' as "title",
    'Review the highlighted fields and try again.' as "description",
    'alert-triangle' as "icon",
    'black' as "color",
    0 as "duration",
    TRUE as "dismissible";

select
    'toast' as "component",
    'toast-nondismissible' as "id",
    'persistent-status' as "trigger",
    'Connection unavailable' as "title",
    'This persistent notification has no manual close control.' as "description",
    0 as "duration",
    FALSE as "dismissible";

select
    'button' as "component";

select
    'Show dismissible error' as "title",
    '#persistent-error' as "link",
    'red' as "color";

select
    'Show non-dismissible status' as "title",
    '#persistent-status' as "link";

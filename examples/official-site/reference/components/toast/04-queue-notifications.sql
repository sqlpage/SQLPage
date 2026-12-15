/*
Queue notifications

Several persistent queued notifications. Toasts with the same position share a container and stack instead of overlapping.
*/
select
    'toast' as "component",
    'toast-stack-one' as "id",
    'queued notifications' as "trigger",
    'Import started' as "title",
    'Preparing records.' as "description",
    0 as "duration";

select
    'toast' as "component",
    'toast-stack-two' as "id",
    'queued notifications' as "trigger",
    'Import running' as "title",
    'Processing records.' as "description",
    0 as "duration";

select
    'toast' as "component",
    'toast-short' as "id",
    'queued notifications' as "trigger",
    'Temporary update' as "title",
    'This message closes shortly.' as "description",
    2000 as "duration";

select
    'button' as "component";

select
    'Show queued notifications' as "title",
    '#queued notifications' as "link";

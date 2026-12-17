/*
Show badges and notifications on buttons

Use an inline badge for a count or label. Set `notification` to show the badge at the corner of the button.
*/
select 'button' as component;

select
    '#inbox' as link,
    'Inbox' as title,
    json_object('title', '42', 'color', 'blue') as badge;

select
    '#updates' as link,
    'Updates' as title,
    json_object('color', 'red', 'notification', true, 'blink', true) as badge;

select
    '#selected' as link,
    'Selected' as title,
    json_object('title', '5', 'color', 'green', 'notification', true) as badge;

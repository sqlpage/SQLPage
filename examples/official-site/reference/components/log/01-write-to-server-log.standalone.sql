/*
Write to the server log

Open the demo to write one message. The page shows its exact text. If you run SQLPage locally, find the matching entry in your terminal.
*/
set message = 'Documentation demo ' || sqlpage.random_string(8) || ' at ' || current_timestamp;
select 'log' as component, 'info' as level, $message as message;
select 'text' as component, 'Message sent to the server log' as title, $message as contents;

/*
Set a custom response header

Set a custom non-standard header for the response. In this example, the response will include a custom header named X-My-Header with the value "my value".
*/
select
    'http_header' as "component",
    'my value' as "X-My-Header";

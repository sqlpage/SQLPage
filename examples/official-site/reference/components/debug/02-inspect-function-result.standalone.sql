/*
Inspect the result of a SQLPage function

Open the example to inspect its request path and HTTP method.
*/
select 'debug' as component, sqlpage.path() as requested_path,
    sqlpage.request_method() as method;

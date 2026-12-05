/*
Return an HTTP 404 status

Open the demo and check the response status in the Network panel. It returns 404 and a readable page.
*/
select 'status_code' as component, 404 as status;
select 'text' as component, 'Sample record not found' as title,
    'The HTTP status of this response is 404. You can inspect it in the Network panel.' as contents;

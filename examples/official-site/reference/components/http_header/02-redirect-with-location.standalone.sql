/*
Redirect with a Location header

Opening the demo sends a Location header. The browser follows it to the component catalog. Inspect the first response in your browser’s Network panel.
*/
select 'http_header' as component, '/components.sql' as "Location";

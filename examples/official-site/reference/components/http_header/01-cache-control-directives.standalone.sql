/*
Set cache control directives

The browser can reuse the cached response for 10 minutes (`max-age`).
Once it expires, the browser can serve the stale response for up to one hour while refreshing it in the background (`stale-while-revalidate`).
If refreshing fails, the browser can use the stale response for up to 24 hours (`stale-if-error`).
*/
select
    'http_header' as "component",
    'public, max-age=600, stale-while-revalidate=3600, stale-if-error=86400' as "Cache-Control";

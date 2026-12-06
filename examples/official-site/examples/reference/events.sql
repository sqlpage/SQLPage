select 'shell' as component, 'Stream of customers' as title,
    '/examples/reference/events.js' as javascript_module;
select 'text' as component, 'Customers received from the stream' as title;
select 'html' as component, '<ol id="customers" aria-live="polite"></ol><p id="stream-status" role="status">Connecting…</p>' as html;

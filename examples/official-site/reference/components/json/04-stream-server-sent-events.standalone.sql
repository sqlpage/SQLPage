/*
Stream query results with server-sent events

[Watch the customer names arrive in a browser](/examples/reference/events.sql), or open the demo to inspect the raw stream. Each customer produces one event. The browser demo closes the EventSource when the response ends.

In a browser, handle each row as a message. Close the connection when the finite query ends to prevent automatic reconnection.

```javascript
const stream = new EventSource('/reference/components/json/04-stream-server-sent-events.standalone.sql');
stream.onmessage = event => console.log(JSON.parse(event.data).name);
stream.onerror = () => stream.close();
```
*/
select 'json' as component, 'sse' as type;
select id, name from customers order by id;

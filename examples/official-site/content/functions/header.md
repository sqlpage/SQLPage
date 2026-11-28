---
icon: heading
since: 0.7.2
category: request-data
summary: Read the value of one HTTP request header.
parameters:
  - name: name
    type: TEXT
    required: true
    description: The name of the HTTP header to read.
---

Reads one [HTTP request header](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers). Names are case-insensitive: `sqlpage.header('User-Agent')` and `sqlpage.header('user-agent')` read the same value. An absent header returns SQL `NULL`.

### Example

Log the [`User-Agent`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/User-Agent) of the browser making the request in the database:

```sql
INSERT INTO user_agent_log (user_agent) VALUES (sqlpage.header('user-agent'));
```

If you need access to all headers at once, use [`sqlpage.headers()`](?function=headers) instead.

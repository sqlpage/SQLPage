/*
Send query results as a single JSON array

Open the demo to get a JSON array containing one object per customer. Select only the columns you want clients to receive.

Clients can also receive JSON or JSON Lines automatically by requesting the same SQL file with an HTTP `Accept` header such as `application/json` or `application/x-ndjson` when the component is omitted, for example:

```
curl -H "Accept: application/json" http://localhost:8080/users.sql
```
*/
select 'json' as component;
select id, name, plan from customers order by id;

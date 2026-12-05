# Set a cookie and read it on the next request

Set the cookie before producing any page content:

```sql
SELECT 'cookie' as component,
        'username' as name,
        'John Doe' as value,
        FALSE AS secure; -- You can remove this if the site is served over HTTPS.
```

On a later request, read the value the browser sent with [`sqlpage.cookie`](/functions.sql?function=cookie). Setting a response cookie does not change the current request.

```sql
SELECT 'text' as component,
         'Your name is ' || COALESCE(sqlpage.cookie('username'), 'not known to us') as contents;
```

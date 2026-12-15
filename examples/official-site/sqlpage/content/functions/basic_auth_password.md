---
icon: key
since: 0.7.2
category: identity-and-security
summary: Read the password sent with HTTP Basic authentication.
return_type: TEXT
---

Returns the password from the [Basic Authentication](https://en.wikipedia.org/wiki/Basic_access_authentication) header of the request.
If the header is absent, SQLPage sends an HTTP Basic challenge. Browsers normally respond by prompting for credentials.

### Example

```sql
SELECT 'authentication' AS component,
    (SELECT password_hash from users where name = sqlpage.basic_auth_username()) AS password_hash,
    sqlpage.basic_auth_password() AS password;
```

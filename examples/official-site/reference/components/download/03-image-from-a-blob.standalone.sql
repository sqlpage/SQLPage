/*
Serve an image stored as a BLOB in the database

Open the demo to download a one-pixel GIF stored as a BLOB in SQLite. [Try a missing image](/reference/components/download/03-image-from-a-blob.standalone.sql?id=2) to get HTTP 404.

### Customize the mime type

In PostgreSQL, you can use the [encode(bytes, format)](https://www.postgresql.org/docs/current/functions-binarystring.html#FUNCTION-ENCODE) function to encode the file content as Base64,
and manually create your own data URL.

```sql
select
    'download' as component,
    'data:' || doc.mime_type || ';base64,' || encode(doc.content::bytea, 'base64') as data_url
from document as doc
where doc.id = $doc_id;
```

 - In Microsoft SQL Server, you can use the [BASE64_ENCODE(bytes)](https://learn.microsoft.com/en-us/sql/t-sql/functions/base64-encode-transact-sql) function to encode the file content as Base64.
 - In MySQL and MariaDB, you can use the [TO_BASE64(str)](https://mariadb.com/docs/server/reference/sql-functions/string-functions/to_base64) function.
*/
set id = coalesce(cast($id as integer), 1);
select 'status_code' as component, 404 as status where not exists (select 1 from demo_images where id = $id);
select 'download' as component, filename, content as data_url from demo_images where id = $id;
select 'text' as component, 'Image not found' as contents where not exists (select 1 from demo_images where id = $id);

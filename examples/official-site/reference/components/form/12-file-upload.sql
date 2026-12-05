/*
File upload

You can use the `file` type to allow the user to upload a file.

The file will be uploaded to the server, and you will be able to access it using the
[`sqlpage.uploaded_file_path`](/functions.sql?function=uploaded_file_path) function.

Here is how you could save the uploaded file to a table in the database:

```sql
INSERT INTO uploaded_file(name, data)
VALUES (
    sqlpage.uploaded_file_name('my_file'),
    sqlpage.read_file_as_data_url(sqlpage.uploaded_file_path('my_file'))
);
```
*/
select
    'form' as "component",
    'multipart/form-data' as "enctype",
    'Upload a picture' as "title",
    'Upload' as "validate",
    '/examples/handle_picture_upload.sql' as "action";

select
    'my_file' as "name",
    'file' as "type",
    'image/png, image/jpeg' as "accept",
    'Picture' as "label",
    'Upload a small picture' as "description",
    TRUE as "required";

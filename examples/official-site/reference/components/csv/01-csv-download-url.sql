/*
Create a CSV download URL

You can create a page that will trigger a download of the CSV file when the user visits it.
The contents will be streamed efficiently from the database to the browser, without being fully loaded in memory.
This makes it possible to download even very large files without overloading the database server, the web server, or the client's browser.

#### `csv_download.sql`

```sql
select 'csv' as component, 'example.csv' as filename;
SELECT * FROM component;
```

This endpoint exports the documentation site’s component catalog. Replace `component` with the table or query you want to export.

Link to `csv_download.sql` from a separate page with the button below. Opening the link starts the download without embedding the CSV data in the page that contains the button.
*/
select 'button' as "component";

select
    'Download my data' as "title",
    '/examples/csv_download.sql' as "link";

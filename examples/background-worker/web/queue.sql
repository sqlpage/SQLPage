set csv = sqlpage.read_file_as_text(sqlpage.uploaded_file_path('sales'));

select 'redirect' as component,
       case when sqlpage.request_method() = 'POST' and $csv is not null
            then '/?report=' || queue_sales_report($csv)::text
            else '/'
       end as link;

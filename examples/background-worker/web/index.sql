-- Let malformed links show the missing report page without a failed UUID cast.
set report_id = case when pg_input_is_valid($report, 'uuid') then $report end;
set report_status = (select status from sales_reports where id = $report_id::uuid);

select 'shell' as component, 'Sales report' as title,
       case when $report_status = 'pending' then 3 end as refresh;

select 'form' as component, 'Upload a sales CSV' as title,
       'multipart/form-data' as enctype, '/queue.sql' as action, 'Upload' as validate
where $report is null;

select 'file' as type, 'sales' as name, 'Sales CSV' as label,
       '.csv,text/csv' as accept, true as required,
       'Use synthetic data with the header sku,quantity. Anyone with the link can view the report.' as description
where $report is null;

select 'text' as component,
       case $report_status
           when 'pending' then 'Waiting for the worker'
           when 'done' then 'Report ready'
           when 'failed' then 'Invalid CSV'
           else 'Report not found'
       end as title,
       case $report_status
           when 'pending' then 'This page checks again every three seconds.'
           when 'failed' then coalesce(
               (select failure_hint from sales_reports where id = $report_id::uuid),
               'Use the header sku,quantity and at least one product with a positive whole quantity.'
           )
       end as contents
where $report is not null;

select unnest(array[
           'Rows: ' || row_count,
           'Products: ' || sku_count,
           'Units: ' || units,
           'Top seller: ' || top_sku || ' (' || top_units || ' units)'
       ]) as contents, true as "break"
from sales_reports
where $report_status = 'done' and id = $report_id::uuid;

select 'Upload another CSV' as contents, '/' as link, true as "break"
where $report is not null;

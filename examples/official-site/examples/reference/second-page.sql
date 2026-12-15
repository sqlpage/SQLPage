select 'dynamic' as component,
    sqlpage.run_sql('examples/reference/shared-shell.sql', json_object('title', 'Second page')) as properties;
select 'text' as component, 'Two pages, one menu' as title,
    '[Open the other page](/reference/components/dynamic/03-include-another-sql-file.standalone.sql) to see the same menu with a different page title.' as contents_md;

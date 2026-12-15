select 'dynamic' as component, sqlpage.run_sql('sqlpage/docs-shell.sql', json_object(
    'title', 'Custom attributes and HTMX | SQLPage',
    'section', 'Guides', 'current', 'Custom attributes and HTMX'
)) as properties;

select 'text' as component, true as article,
    sqlpage.read_file_as_text('html_attributes.md') as contents_md;

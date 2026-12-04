-- Resolve a catalog key, not a caller-supplied path.
set example_file = (
    select path from native_example where component = $entry and number = $number
);

select 'docs-example' as component, number, title, description as description_md,
    sqlpage.read_file_as_text(path) as source, path as demo_link, true as preview
from native_example where component = $entry and number = $number;

select 'dynamic' as component, sqlpage.run_sql($example_file) as properties
where $example_file is not null;

select 'docs-example' as component, true as end_result
where $example_file is not null;

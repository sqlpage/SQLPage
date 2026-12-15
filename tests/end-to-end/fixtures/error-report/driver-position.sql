select 'text' as component, 'Earlier rows' as title;

select 'é',
    diagnostic_missing_column from (select 1 as existing_column) actual;

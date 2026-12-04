-- this test is skipped on MSSQL and postgres because their json_object function has a different syntax
-- The unused `note` key only matters if the JSON is printed as text instead of being parsed:
-- the page would then contain the word "error", which fails the test.
select 'columns' as component;
select
	'Case' as title,
	case when 'x' != '' then json_object('description', 'It works !', 'note', 'error') else null end as item,
	case when '' != '' then json_object('description', 'hidden', 'note', 'error') else null end as item
;

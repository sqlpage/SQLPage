-- The invalid pattern is passed to the function after the database returns a row.
select 'text' as component, 'Before the error' as title;

select sqlpage.regex_match('[a-z]', pattern) as matched,
    sqlpage.regex_match(pattern, 'test') as contents
from (select '[' as pattern) input;

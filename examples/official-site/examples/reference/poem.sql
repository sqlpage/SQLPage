set poem = case when $action = 'saved' then sqlpage.cookie('docs_poem') else :poem end;
select 'cookie' as component, 'docs_poem' as name, :poem as value, false as secure
where $action = 'save' and :poem is not null and length(:poem) between 1 and 200;
select 'text' as component, case when $action in ('save', 'saved') then 'Saved poem' else 'Poem preview' end as title,
    coalesce($poem, 'No poem saved yet.') as contents
where length(coalesce($poem, '')) between 1 and 200 or $action = 'saved';
select 'text' as component, 'Enter a poem of 1 to 200 characters.' as contents
where $action in ('save', 'preview') and length(coalesce($poem, '')) not between 1 and 200;
select 'text' as component, '[Read the saved poem](/examples/reference/poem.sql?action=saved) | [Write another poem](/component.sql?component=button#example-7)' as contents_md;

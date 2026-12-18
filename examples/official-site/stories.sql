set filter = nullif($filter, '');
set story_title = (select title from success_story where slug = $id);
set list_link = sqlpage.link('/stories', json_object('filter', $filter));
set visible_stories = (
    select json_group_array(slug)
    from success_story
    where $filter is null or exists (
        select 1 from json_each(tags) where value = $filter collate nocase
    )
);

select 'status_code' as component, 404 as status
where $id is not null and $story_title is null;

select 'shell-docs' as component,
    coalesce($story_title || ' | SQLPage Success Stories', 'SQLPage Success Stories') as title;

select 'text' as component,
    'SQLPage Success Stories' as title,
    'See what people have built with SQLPage.' as contents
where $id is null;

select 'facet' as component,
    'Filter by tag' as description,
    '/stories' as all_link,
    'All stories' as all_title,
    $filter is null as all_active
where $id is null;
select tag.value as title,
    sqlpage.link('/stories', json_object('filter', tag.value)) as link,
    tag.value = $filter collate nocase as active
from success_story, json_each(tags) as tag
where $id is null
group by tag.value
order by tag.value;

select 'card' as component, 2 as columns
where $id is null and json_array_length($visible_stories) > 0;
select title, summary as description,
    sqlpage.link('/stories', json_object('id', slug, 'filter', $filter)) as link
from success_story
where $id is null and slug in (select value from json_each($visible_stories))
order by title;

select 'text' as component, 'No stories match this tag.' as contents
where $id is null and json_array_length($visible_stories) = 0;

select 'text' as component;
select 'Back to stories' as contents, $list_link as link
where $id is not null;

select 'text' as component,
    title, details_md as contents_md, true as article
from success_story
where slug = $id;

select 'list' as component, 'Links' as title
where $story_title is not null;
select 'Read the original write-up' as title, source_url as link
from success_story where slug = $id
union all
select 'View the project', project_url
from success_story where slug = $id and project_url is not null;

select 'text' as component, 'Story not found' as title
where $id is not null and $story_title is null;

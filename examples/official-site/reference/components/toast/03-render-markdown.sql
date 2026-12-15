/*
Render Markdown

A persistent rich Markdown notification. Markdown takes precedence over plain text and renders emphasis and a link as HTML, while plain-text content remains escaped.
*/
select
    'toast' as "component",
    'toast-markdown' as "id",
    'rich-notifications' as "trigger",
    'Release available' as "title",
    '<strong>This fallback stays escaped</strong>' as "description",
    'Version **2.0** is ready. [Read the notes](https://example.com/releases).' as "description_md",
    'blue' as "color",
    0 as "duration";

select
    'toast' as "component",
    'toast-plain' as "id",
    'rich-notifications' as "trigger",
    '<strong>Plain text stays escaped</strong>' as "description",
    'white' as "color",
    0 as "duration";

select
    'button' as "component";

select
    'Show rich notifications' as "title",
    '#rich-notifications' as "link";

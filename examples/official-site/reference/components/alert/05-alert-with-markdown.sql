/*
An alert message with a Markdown-formatted description
*/
select
    'alert' as "component",
    'Free and open source' as "title",
    'free-rights' as "icon",
    'info' as "color",
    '*SQLPage* is entirely free and open source. You can **contribute** to it on [GitHub](https://github.com/sqlpage/SQLPage).' as "description_md";

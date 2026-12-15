/*
Show an illustration

It's possible to use an icon or an image to illustrate the problem.
*/
select
    'empty_state' as "component",
    'A critical problem has occurred' as "title",
    'mood-wrrr' as "icon",
    'SQLPage can do a lot of things, but this is not one of them.

Please restart your browser and **cross your fingers**.' as "description_md",
    'Back to components' as "link_text",
    'rotate-clockwise' as "link_icon",
    '/components.sql' as "link";

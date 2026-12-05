/*
Cards with embedded content

The first card embeds a SQLPage chart as a page fragment. The second embeds a video player in an iframe with its own `height` and `allow` attributes.
*/
select
    'card' as "component",
    'Card with embedded remote content' as "title",
    2 as "columns";

select
    'Embedded Chart' as "title",
    '/examples/chart.sql' as "embed";

select
    'Embedded Video' as "title",
    'https://www.youtube.com/embed/mXdgmSdaXkg' as "embed",
    'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share' as "allow",
    'iframe' as "embed_mode",
    '350' as "height";

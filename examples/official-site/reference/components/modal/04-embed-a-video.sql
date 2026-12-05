/*
Example of modal video content
*/
select
    'modal' as "component",
    'my_embed_video_modal' as "id",
    'Embedded video content' as "title",
    'Close' as "close",
    'https://www.youtube.com/embed/mXdgmSdaXkg' as "embed",
    'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share' as "allow",
    'iframe' as "embed_mode",
    '350' as "height";

select
    'text' as "component",
    'Open a [modal with a video](#my_embed_video_modal)' as "contents_md";

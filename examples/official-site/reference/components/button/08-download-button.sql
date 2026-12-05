/*
A button that downloads a file

A button that downloads a file when clicked, and prevents search engines from following the link.
*/
select 'button' as "component";

select
    '/sqlpage_introduction_video.mp4' as "link",
    'Download Video' as "title",
    'download' as "icon",
    'Introduction Video.webm' as "download",
    'nofollow' as "rel";

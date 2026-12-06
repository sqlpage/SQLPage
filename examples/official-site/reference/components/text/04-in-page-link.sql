/*
An intra-page link to a section of the page
*/
select
    'text' as "component",
    'This is a link to the [next paragraph](#my-paragraph). You can open this link in a new tab and the page will scroll to the paragraph on load.' as "contents_md";

select
    'text' as "component",
    'my-paragraph' as "id",
    'This **is** the next paragraph.' as "contents_md";

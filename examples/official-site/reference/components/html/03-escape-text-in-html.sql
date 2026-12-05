/*
Escape text in HTML

Use the `text` property to display user-generated content literally, including any HTML tags it contains.
*/
select
    'html' as "component";

select
    '<p>The following is displayed as text: <mark>' as "html",
    '<script>alert(''Failed XSS attack!'')</script>' as "text",
    '</mark>. Phew! That was close!</p>' as "post_html";

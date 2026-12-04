/*
Sanitize text before rendering HTML

In order to include user-generated content that should be sanitized, use the `text` property instead of `html`. The `text` property will display the text as-is, without interpreting any HTML tags.
*/
select
    'html' as "component";

select
    '<p>The following will be sanitized: <mark>' as "html",
    '<script>alert(''Failed XSS attack!'')</script>' as "text",
    '</mark>. Phew! That was close!</p>' as "post_html";

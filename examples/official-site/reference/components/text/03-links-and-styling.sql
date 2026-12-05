/*
Rendering a paragraph with links and styling
*/
select
    'text' as "component",
    'About SQL' as "title";

select
    'SQL' as "contents",
    TRUE as "bold",
    TRUE as "italics";

select
    ' is a domain-specific language used in programming and designed for managing data held in a ' as "contents";

select
    'relational database management system' as "contents",
    'https://en.wikipedia.org/wiki/Relational_database' as "link";

select '. It is particularly useful in handling structured data.' as "contents";

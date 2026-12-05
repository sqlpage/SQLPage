/*
Group inputs under headers

With the header type, you can group your input fields based on a theme. For example, you can categorize fields according to a person's identity and their contact information.
*/
select
    'form' as "component",
    'Information about the person' as "title";

select
    'header' as "type",
    'Identity' as "label";

select 'Name' as "name"
union all select 'Surname';

select
    'header' as "type",
    'Contact' as "label";

select
    'phone' as "name",
    'Phone number' as "label";

select 'Email' as "name";

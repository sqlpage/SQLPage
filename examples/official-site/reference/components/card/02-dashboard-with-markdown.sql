/*
A dashboard with Markdown descriptions

You can use cards to display a dashboard with quick access to important information. Use [markdown](https://www.markdownguide.org/basic-syntax) to format the text.
*/
select 'card' as component, 3 as columns;
select '**' || count(*) || '** active customers' as description_md, 'users' as icon,
    true as active from customers where status = 'Active';
select '**' || sum(seats) || '** seats' as description_md, 'armchair' as icon from customers;
select '**' || count(*) || '** resolved tickets' as description_md, 'check' as icon from tickets;

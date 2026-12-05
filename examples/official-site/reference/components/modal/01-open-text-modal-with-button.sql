/*
Open a text modal with a button

This example shows how to create a modal box that displays a paragraph of text. The modal window is opened with the help of a button.
*/
select
    'modal' as "component",
    'my_modal' as "id",
    'A modal box' as "title",
    'Close' as "close";

select
    'I''m a modal window, and I allow you to display additional information or help for the user.' as "contents";

select 'button' as "component";

select
    'Open a simple modal' as "title",
    '#my_modal' as "link";

/*
Cards with different widths

Beautifully colored cards with variable width. The blue card (width 6) takes half the screen, whereas of the red and green cards have the default width of 3
*/
select
    'card' as "component",
    'Beautifully colored cards' as "title";

select
    'Red card' as "title",
    'red' as "color",
    'red-lt' as "background_color",
    'Penalty! You are out!' as "description",
    'play-football' as "icon";

select
    'Blue card' as "title",
    'blue' as "color",
    6 as "width",
    'blue-lt' as "background_color",
    'The Blue Card facilitates migration of foreigners to Europe.' as "description",
    'currency-euro' as "icon";

select
    'Green card' as "title",
    'green' as "color",
    'green-lt' as "background_color",
    'Welcome to the United States of America !' as "description",
    'user-dollar' as "icon";

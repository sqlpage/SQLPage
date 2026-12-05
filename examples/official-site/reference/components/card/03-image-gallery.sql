/*
A gallery of images
*/
select
    'card' as "component",
    'My favorite animals in pictures' as "title",
    3 as "columns";

select
    'Lynx' as "title",
    'The **lynx** is a medium-sized **wild cat** native to Northern, Central and Eastern Europe to Central Asia and Siberia, the Tibetan Plateau and the Himalayas.' as "description_md",
    'A Eurasian lynx' as "top_image_alt",
    'https://upload.wikimedia.org/wikipedia/commons/thumb/3/3a/Lynx_lynx_-_05.jpg/330px-Lynx_lynx_-_05.jpg' as "top_image",
    330 as "top_image_width",
    495 as "top_image_height",
    TRUE as "top_image_lazy",
    'star' as "icon";

select
    'Squirrel' as "title",
    'The **chipmunk** is a small, striped rodent of the family Sciuridae. Chipmunks are found in North America, with the exception of the Siberian chipmunk which is found primarily in Asia.' as "description_md",
    'A squirrel eating a nut' as "top_image_alt",
    'https://upload.wikimedia.org/wikipedia/commons/thumb/4/4a/American_squirrel_eating_nut%2C_13_Jun_2013.JPG/330px-American_squirrel_eating_nut%2C_13_Jun_2013.JPG' as "top_image",
    330 as "top_image_width",
    495 as "top_image_height",
    TRUE as "top_image_lazy";

select
    'Spider' as "title",
    'The **jumping spider family** (_Salticidae_) contains more than 600 described genera and about *6000 described species*, making it the largest family of spiders with about 13% of all species.' as "description_md",
    'An orb weaver spinning a web' as "top_image_alt",
    'https://upload.wikimedia.org/wikipedia/commons/thumb/0/0f/Australian_orb_weaver_spinning_web.jpg/330px-Australian_orb_weaver_spinning_web.jpg' as "top_image",
    330 as "top_image_width",
    495 as "top_image_height",
    TRUE as "top_image_lazy";

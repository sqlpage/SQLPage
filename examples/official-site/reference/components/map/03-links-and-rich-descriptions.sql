/*
Maps with links and rich descriptions

Demonstrates how to create an engaging map with custom icons, colors, rich descriptions with markdown support, and connecting points with lines.
Perfect for visualizing multi-dimensional relationships between points on a map, like routes between locations.

Note that the map tile source is set to a MapTiler map. The API key included in the URL in this demo will not work on your own website.
You should get your own API key at [MapTiler](https://www.maptiler.com/cloud/).
*/
select
    'map' as "component",
    'Paris' as "title",
    13 as "zoom",
    48.85 as "latitude",
    2.34 as "longitude",
    'https://api.maptiler.com/maps/streets-v2/{z}/{x}/{y}.png?key=RwoF6Y3gcKx4OBMbvqOY' as "tile_source";

select
    'Notre Dame' as "title",
    'building-castle' as "icon",
    'indigo' as "color",
    48.853 as "latitude",
    2.3498 as "longitude",
    'A beautiful cathedral.' as "description_md",
    'https://en.wikipedia.org/wiki/Notre-Dame_de_Paris' as "link";

select
    'Eiffel Tower' as "title",
    'tower' as "icon",
    'red' as "color",
    48.8584 as "latitude",
    2.2945 as "longitude",
    'A tall tower. [Wikipedia](https://en.wikipedia.org/wiki/Eiffel_Tower)' as "description_md";

select
    'Tower to Cathedral' as "title",
    JSON('{"type":"LineString","coordinates":[[2.2945,48.8584],[2.3498,48.8530]]}') as "geojson",
    'teal' as "color",
    'A nice 45 minutes walk.' as "description";

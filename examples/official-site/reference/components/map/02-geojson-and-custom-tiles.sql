/*
Advanced map customization using GeoJSON and custom map tiles

This example demonstrates using topographic map tiles, custom marker styling,
and clickable markers that link to external content - perfect for educational or tourism applications.

The [GeoJSON](https://en.wikipedia.org/wiki/GeoJSON) feature here is a single point. Its coordinates are `[longitude, latitude]`; the top-level `latitude` and `longitude` set the map's initial center.

 - You can generate GeoJSON data from PostGIS geometries using the [`ST_AsGeoJSON`](https://postgis.net/docs/ST_AsGeoJSON.html) function.
 - In spatialite, you can use the [`AsGeoJSON`](https://www.gaia-gis.it/gaia-sins/spatialite-sql-5.1.0.html#p3misc) function.
 - In MySQL, you can use the [`ST_AsGeoJSON()`](https://dev.mysql.com/doc/refman/8.0/en/spatial-geojson-functions.html#function_st-asgeojson) function.
*/
select
    'map' as "component",
    5 as "zoom",
    8 as "max_zoom",
    600 as "height",
    -25 as "latitude",
    28 as "longitude",
    'https://{s}.tile.opentopomap.org/{z}/{x}/{y}.png' as "tile_source",
    '' as "attribution";

with places(place, longitude, latitude) as (values ('Mvezo, Birth Place of Nelson Mandela', 28.49, -31.96))
select
    'peace' as "icon",
    20 as "size",
    'https://en.wikipedia.org/wiki/Nelson_Mandela' as "link",
    json_object('type', 'Feature', 'properties', json_object('title', place),
        'geometry', json_object('type', 'Point', 'coordinates', json_array(longitude, latitude))) as "geojson" from places;

select
    'text' as "component",
    'Map data: [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright), SRTM. Map style: [© OpenTopoMap](https://opentopomap.org/) ([CC BY-SA](https://creativecommons.org/licenses/by-sa/3.0/)).' as "contents_md";

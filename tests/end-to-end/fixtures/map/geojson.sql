SELECT 'map' AS component, 200 AS height, '' AS tile_source;

SELECT '{
    "type": "Feature",
    "geometry": {"type": "Point", "coordinates": [2.35, 48.85]},
    "properties": {"title": "Paris", "attribution": "<strong>Feature credit</strong>"}
}' AS geojson;

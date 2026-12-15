/*
A table with some presentation options

The initial search for NCC- hides USS Defiant, whose registry starts with IX-. Clear the search to see all six ships.
*/
select
    'table' as "component",
    TRUE as "hover",
    TRUE as "striped_rows",
    'Some Star Trek Starfleet starships' as "description",
    TRUE as "small",
    'NCC-' as "initial_search_value";

select 'USS Enterprise' as "name", 'NCC-1701-C' as "registry", 'Ambassador' as "class"
union all select 'USS Archer', 'NCC-44278', 'Archer'
union all select 'USS Endeavour', 'NCC-06', 'Columbia'
union all select 'USS Constellation', 'NCC-1974', 'Constellation'
union all select 'USS Dakota', 'NCC-63892', 'Akira'
union all select 'USS Defiant', 'IX-74205', 'Defiant';

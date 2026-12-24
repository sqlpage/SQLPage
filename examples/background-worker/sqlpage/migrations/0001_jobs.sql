-- Two synthetic experiments, with request times in milliseconds.
create table experiments (
    name text primary key,
    control_ms text not null,
    variant_ms text not null
);

insert into experiments values
    ('cache', '[91,103,98,113,110,114,121,99,107,119,113,105]',
              '[90,99,103,102,105,89,99,107,97,95,103,110]'),
    ('index', '[40,51,50,43,56,49,54,40,55,47]',
              '[49,44,55,51,40,53,44,43,51,55]');

create table comparisons (
    id integer primary key,
    experiment text not null,
    control_ms text not null,
    variant_ms text not null,
    extreme integer,
    total integer,
    unique (experiment, control_ms, variant_ms)
);

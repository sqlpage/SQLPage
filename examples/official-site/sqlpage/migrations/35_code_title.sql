-- Documentation for the title component
INSERT INTO component (name, description, icon, introduced_in_version) VALUES (
    'title',
    '`level` sets the HTML heading (`h1` through `h6`). Use level 1 for the page title, level 2 for sections, and level 3 for subsections so readers can navigate by heading.',
    'letter-case-upper',
    '0.19.0'
);

INSERT INTO parameter (component,name,description,type,top_level,optional) VALUES (
    'title',
    'center',
    'Whether to center the title.',
    'BOOLEAN',
    TRUE,
    TRUE
),(
    'title',
    'contents',
    'A text to display.',
    'TEXT',
    TRUE,
    FALSE
),(
    'title',
    'level',
    'Set the heading level (default level is 1)',
    'INTEGER',
    TRUE,
    TRUE   
);

-- Insert example(s) for the component
INSERT INTO example(component, description, properties) VALUES (
    'title',
    'Displays several titles with different levels.',
    JSON(
        '[
            {"component":"title","contents":"Level 1"},
            {"component":"title","contents":"Level 2","level": 2},
            {"component":"title","contents":"Level 3","level": 3}
        ]'
    )
);

INSERT INTO example(component, description, properties) VALUES (
    'title',
    'Displays a centered title.',
    JSON(
        '[
            {"component":"title","contents":"Level 1","center": true}
        ]'
    )
);

-- Documentation for the code component
INSERT INTO component (name, description, icon, introduced_in_version) VALUES (
    'code',
    'Displays one or many blocks of code from a programming language or formated text as XML or JSON.',
    'code',
    '0.19.0'
);

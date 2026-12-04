-- Documentation for the RSS component
INSERT INTO
    component (name, description, icon, introduced_in_version)
VALUES
    (
        'html',
        'Include raw HTML in the output. For advanced users only. Use this component to create complex layouts or to include external content.
    Be very careful when using this component with user-generated content, as it can lead to security vulnerabilities.
    Use this component only if you are familiar with the security implications of including raw HTML, and understand the risks of cross-site scripting (XSS) attacks.',
        'html',
        '0.25.0'
    );

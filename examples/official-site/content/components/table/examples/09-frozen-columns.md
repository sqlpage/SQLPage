---
rows:
  - component: table
    freeze_columns: true
    freeze_headers: true
  - feature: SQL Execution
    description: Fully compatible with existing databases SQL dialects, executes any SQL query.
    benefits: Short learning curve, easy to use, interoperable with existing tools.
  - feature: Data Visualization
    description: 'Automatic visualizations of query results: graphs, plots, pie charts, heatmaps, etc.'
    benefits: Quickly analyze data trends, attractive and easy to understand, no external visualization tools
      or languages to learn.
  - feature: User Authentication
    description: Supports user sessions, from basic auth to single sign-on.
    benefits: Secure, enforces access control policies, and provides a customizable security layer.
  - feature: APIs
    description: Allows building JSON REST APIs and integrating with external APIs.
    benefits: Enables automation and integration with other platforms, facilitates data exchange.
  - feature: Files
    description: File uploads, downloads and processing. Supports local filesystem and database storage.
    benefits: Convenient file management, secure data handling, flexible storage options, integrates with existing
      systems.
  - feature: Maps
    description: Supports GeoJSON and is compatible with GIS data for map visualization.
    benefits: Geospatial data representation, integrates with geographic information systems.
  - feature: Custom Components
    description: Build advanced features using HTML, JavaScript, and CSS.
    benefits: Tailor-made user experiences, easy to implement custom UI requirements.
  - feature: Forms
    description: Insert and update data in databases based on user input.
    benefits: Simplified data input and management, efficient user interactions with databases.
  - feature: DB Compatibility
    description: Works with MySQL, PostgreSQL, SQLite, Microsoft SQL Server and compatible databases.
    benefits: Broad compatibility with popular database systems, ensures seamless integration.
  - feature: Security
    description: 'Built-in protection against common web vulnerabilities: no SQL injection, no XSS.'
    benefits: Passes audits and security reviews, reduces the risk of data breaches.
  - feature: Performance
    description: Designed for performance, with a focus on efficient data processing and minimal overhead.
    benefits: Quickly processes large datasets, handles high volumes of requests, and minimizes server load.
  - _sqlpage_footer: true
    feature: Summary
    description: Summarizes the features of the product.
    benefits: Provides a quick overview of the product's features and benefits.
---

`freeze_columns` keeps the first column visible when scrolling sideways. `freeze_headers` keeps the column names visible when scrolling down. The footer in this example scrolls normally; set `freeze_footers` to pin it too.

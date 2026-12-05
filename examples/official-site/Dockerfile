FROM lovasoa/sqlpage:main

ENV SQLPAGE_CONFIGURATION_DIRECTORY=/var/www/sqlpage
COPY --chown=sqlpage:sqlpage . /var/www

# Require the packaged catalog even when the deployment sets a database URL.
CMD ["/usr/bin/env", "SQLPAGE_DATABASE_URL=sqlite:///var/www/sqlpage/sqlpage.db?mode=rw", "/usr/local/bin/sqlpage"]

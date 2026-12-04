top
name TEXT required: The name of the cookie to set.
domain TEXT optional: The domain for which the cookie will be sent. If not specified, the cookie will be sent for all domains.
expires TIMESTAMP optional: The date at which the cookie expires (either a timestamp or a date object). If not specified, the cookie will expire when the browser is closed.
http_only BOOLEAN optional: Whether the cookie should only be accessible via HTTP and not via client-side scripts. If explicitly set to false, the cookie will be accessible via both HTTP and client-side scripts.
max_age INTEGER optional: The maximum age of the cookie in seconds. number of seconds until the cookie expires. If both Expires and Max-Age are set, Max-Age has precedence.
path TEXT optional: The path for which the cookie will be sent. If not specified, the cookie will be sent for all paths.
remove BOOLEAN optional: Set to TRUE to remove the cookie from the client browser. When specified, other parameters are ignored.
same_site TEXT optional: Whether the cookie should only be sent for requests originating from the same site. See owasp.org/www-community/SameSite. `strict` is the recommended and default value, but you may want to set it to `lax` if you want your users to keep their session when they click on a link to your site from an external site.
secure BOOLEAN optional: Whether the cookie should only be sent over a secure (HTTPS) connection. Defaults to TRUE.
value TEXT optional: The value of the cookie to set.

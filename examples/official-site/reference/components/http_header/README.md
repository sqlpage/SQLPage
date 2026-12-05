Set response headers for caching, content types, and more.

Put this component at the beginning of the page, before any response content is sent. Set custom headers to control caching, specify the response media type, or redirect the visitor.

Any valid HTTP header name can be used as a top-level parameter for this component.

If your header's name contains a dash or any other special character,
you will have to use your database's quoting mechanism to declare it.
In standard SQL, you can use double quotes to quote identifiers (like "X-My-Header"),
in Microsoft SQL Server, you can use square brackets (like [X-My-Header]).

## Top-level parameters

 - **Access-Control-Allow-Origin** (TEXT): Specifies which origins are allowed to access the resource in a cross-origin request, used for implementing Cross-Origin Resource Sharing (CORS).
 - **Cache-Control** (TEXT): Directives for how long the page should be cached by the browser. Set this to max-age=N to keep the page in cache for N seconds.
 - **Content-Disposition** (TEXT): Provides instructions on how the response content should be displayed or handled by the client, such as inline or as an attachment.
 - **Location** (TEXT): Specifies the URL to redirect the client to, usually used in 3xx redirection responses.
 - **Set-Cookie** (TEXT): Sets a cookie in the client browser, used for session management and storing user-related information.

## Top level attributes

 - **link** (TEXT): The URL to redirect the user to if they are not logged in. If this parameter is not specified, the user will stay on the current page, but be asked to log in using a popup in their browser (HTTP basic authentication).
 - **password** (TEXT): The password that was sent by the user. You can set this to :password if you have a login form leading to your page.
 - **password_hash** (TEXT): The hash of the password that you stored for the user that is currently trying to log in. These hashes can be generated ahead of time using a tool like https://argon2.online/.

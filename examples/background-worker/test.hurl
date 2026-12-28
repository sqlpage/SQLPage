GET http://localhost:8080/
HTTP 200
[Asserts]
body contains "Upload a sales CSV"
body not contains "data-sqlpage-error"

# A zero quantity rejects the whole file. The next upload must still finish.
POST http://localhost:8080/queue.sql
[Multipart]
sales: file,bad.csv; text/csv
HTTP 302
[Captures]
invalid: header "Location"
[Asserts]
header "Location" matches "^/\\?report=[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$"

GET http://localhost:8080{{invalid}}
[Options]
retry: 60
retry-interval: 1s
HTTP 200
[Asserts]
body contains "Invalid CSV"
body contains "Data row 2 needs a whole quantity from 1 to 2,147,483,647."
body not contains "Report ready"
body not contains "INK-04"
body not contains "Traceback"
body not contains "data-sqlpage-error"

# PEN-01 wins only when both of its rows count.
POST http://localhost:8080/queue.sql
[Multipart]
sales: file,sales.csv; text/csv
HTTP 302
[Captures]
report: header "Location"
[Asserts]
header "Location" matches "^/\\?report=[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$"
header "Location" != "{{invalid}}"

GET http://localhost:8080{{report}}
[Options]
retry: 60
retry-interval: 1s
HTTP 200
[Asserts]
body contains "Report ready"
body contains "Rows: 4"
body contains "Products: 3"
body contains "Units: 17"
body contains "Top seller: PEN-01 (8 units)"
body not contains "PEN-01,3"
body not contains "data-sqlpage-error"

# A deliberate repeat should return the saved report.
POST http://localhost:8080/queue.sql
[Multipart]
sales: file,sales.csv; text/csv
HTTP 302
[Asserts]
header "Location" == "{{report}}"

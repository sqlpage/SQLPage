# Process an uploaded CSV in the background

Upload a sales file, close the tab and open the report link again. SQLPage
saves the file and returns the link. A Python worker reads the rows and
adds up the quantities for each product.

## Try it

From this directory, run `docker compose up --build`. Open
[localhost:8080](http://localhost:8080) and upload [sales.csv](sales.csv).

The biggest single line is seven mugs. The pens appear twice, on lines
for three and five units. The worker should report four rows, three
products and 17 units, with **PEN-01** on top at eight units.

- Upload the same file again. Compare the two URLs. You should get the
  original report, even if the first upload has already finished.
- Try [bad.csv](bad.csv). The report points to the quantity in data row 2
  (the third line including the header). Change the zero to a positive
  number and upload again. Keep both links. The first still shows the
  error and the second opens the corrected report. Reports saved before
  row hints were added keep their original message.
- In another terminal, run `docker compose stop worker`. Upload a different
  file and keep the link. Run `docker compose start worker` and reopen the
  link. The worker picks up the waiting file even though it missed the
  notification.

Use synthetic UTF-8 CSVs with the header `sku,quantity` and at least one row.
A SKU has 1–64 letters (A–Z or a–z), digits, dots, dashes or underscores.
Quantities are positive whole numbers up to 2,147,483,647. If two totals
tie, the first SKU in alphabetical order wins.

## What wakes the worker?

[queue.sql](web/queue.sql) reads the file during the upload request. The
[database function](sqlpage/migrations/0001_jobs.sql) saves the text under
a UUID. A unique index on the digest of the text makes a repeat upload
return that UUID. Changing a line ending can give you a different report.

PostgreSQL sends a notification when a new row commits. The
[worker](worker.py) listens first, then checks the table for waiting work.
The notification carries no data. One wake-up can cover several files.

The worker locks one pending row while it parses the CSV and saves the
result in the same transaction. A crash releases the lock and leaves
the row pending. A second worker can skip a locked row. An idle worker
checks again after 30 seconds in case a lock was released without a
new notification.

The example reads the file into memory. Keep uploads small. For very
large files, store the file separately and queue its location. This
demo has no sign-in. Anyone with the link can read the report, and
identical uploads share one URL. For a private app, check the owner on
each request and include the owner in the unique index.

## Tests and cleanup

- Run `python3 -m unittest test_worker` here to check the calculation
  with Python 3.12 or later. No database is needed.
- Stop the demo before running the HTTP test. From the repository root,
  run `scripts/test-examples-hurl.sh examples/background-worker` with
  Docker Compose and Hurl installed. The test waits for the result by
  retrying only the reads.

`docker compose down` keeps the reports in a named volume.
`docker compose down --volumes` deletes the uploaded data and reports
for this demo.

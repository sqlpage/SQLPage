# Run a calculation after the request ends

How often would shuffling two groups of request times produce a difference
in means at least as large as the one we observed? The cache experiment has
2,704,156 ways to assign its 24 observations to two equal groups.

SQLPage saves the inputs in SQLite and redirects immediately. A Python
worker checks all the assignments and saves the count in the same row.
You can stop SQLPage before the worker starts.

## Try it locally

Use SQLPage with SQLite and Python 3.10 or later. No Python packages are
required. Start in this directory with no existing `jobs.db`.

```sh
LISTEN_ON=127.0.0.1:8080 DATABASE_URL='sqlite://./jobs.db?mode=rwc' \
  sqlpage --web-root web --config-dir sqlpage
```

1. Open [the comparison page](http://127.0.0.1:8080/). Choose **cache**
   and click **Queue comparison**. Job 1 is pending. Try the same selection
   again. You still have one job.
2. Stop SQLPage with Ctrl+C. Run `python3 worker.py` in this directory.
   It prints `Job 1: 66610 of 2704156`. Run it again to see `Idle`.
3. Restart SQLPage with the same command and reload the page. Job 1 is
   done. The observed gap was 7.83 ms. About 2.46% of assignments had
   at least this gap in either direction.
4. Queue **index** and run the worker in a second terminal. Refresh to
   see both results. The second gap is zero, so all 184,756 assignments
   qualify.

## How it works

- [queue.sql](web/queue.sql) accepts only an experiment name. One insert
  copies both samples from the database. The unique constraint lets you
  retry a lost response with unchanged inputs. Changed samples get a new
  job number and leave the previous result intact.
- [worker.py](worker.py) reads the oldest pending job, releases the read
  cursor and computes outside the write transaction. It only saves a result
  if the same inputs are still pending. If interrupted, check the page and
  run the worker again. The calculation can repeat.
- [index.sql](web/index.sql) reads the snapshots and results. A refresh
  never requests more work.

This single-user example uses synthetic timings. Keep the database outside
the web root on local disk. Run one worker at a time, once per pending job.
Use two JSON arrays of equal length with 1 to 12 nonnegative integer
timings each. The number of assignments grows quickly. For other data,
consider whether the group labels can reasonably be exchanged.

Run `python3 test_worker.py` to check the handoff in a temporary database.

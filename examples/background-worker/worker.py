"""Summarize one uploaded sales report per PostgreSQL transaction."""

import csv
import os
import re
import signal
from collections import Counter
from io import StringIO

MAX_INT = 2_147_483_647


def summarize(text):
    rows = csv.reader(StringIO(text.removeprefix("\ufeff"), newline=""), strict=True)
    if next(rows, None) != ["sku", "quantity"]:
        raise ValueError

    totals = Counter()
    for count, (sku, quantity) in enumerate(rows, 1):
        if not re.fullmatch(r"[A-Za-z0-9._-]{1,64}", sku):
            raise ValueError
        if not re.fullmatch(r"[0-9]{1,10}", quantity):
            raise ValueError
        units = int(quantity)
        if not 1 <= units <= MAX_INT or count > MAX_INT:
            raise ValueError
        totals[sku] += units

    if not totals:
        raise ValueError
    top = min(totals, key=lambda sku: (-totals[sku], sku))
    return count, len(totals), sum(totals.values()), top, totals[top]


def work_one(db):
    # Keep the lock through the calculation. A crash rolls the whole job back.
    with db.transaction():
        row = db.execute("""
            SELECT id, csv_data FROM sales_reports
            WHERE status = 'pending'
            ORDER BY created_at, id LIMIT 1 FOR UPDATE SKIP LOCKED
        """).fetchone()
        if row is None:
            return False
        job_id, text = row
        try:
            result = summarize(text)
        except (ValueError, csv.Error):
            db.execute("""
                UPDATE sales_reports SET status = 'failed'
                WHERE id = %s
            """, (job_id,))
        else:
            db.execute("""
                UPDATE sales_reports SET status = 'done',
                    row_count = %s, sku_count = %s, units = %s,
                    top_sku = %s, top_units = %s
                WHERE id = %s
            """, (*result, job_id))
    return True


def main():
    import psycopg

    stopping = False

    def stop(signum, frame):
        nonlocal stopping
        stopping = True

    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGTERM, stop)
    url = os.environ["DATABASE_URL"]
    try:
        with (
            psycopg.connect(url, autocommit=True) as listener,
            psycopg.connect(url, autocommit=True) as db,
        ):
            # Listen before draining. Commits during a job wake the idle listener.
            listener.execute("LISTEN sales_reports")
            while not stopping:
                if work_one(db):
                    continue
                # Wait on the socket, checking for shutdown once a second.
                # Recheck after 30s in case another worker rolled back a lock.
                for _ in range(30):
                    if stopping or list(listener.notifies(timeout=1, stop_after=1)):
                        break
    except psycopg.Error:
        # Compose restarts the worker, which listens and drains again.
        raise SystemExit("PostgreSQL error. Restart the worker.") from None


if __name__ == "__main__":
    main()

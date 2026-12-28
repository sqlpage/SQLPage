"""Summarize one uploaded sales report per PostgreSQL transaction."""

import csv
import os
import re
import signal
from collections import Counter
from io import StringIO

MAX_INT = 2_147_483_647


class InvalidCSV(ValueError):
    """Public instructions only. Never include uploaded values."""


def summarize(text):
    rows = csv.reader(StringIO(text.removeprefix("\ufeff"), newline=""), strict=True)
    if next(rows, None) != ["sku", "quantity"]:
        raise InvalidCSV("Use the header sku,quantity.")

    totals = Counter()
    for count, row in enumerate(rows, 1):
        if count > MAX_INT:
            raise InvalidCSV("The file has too many data rows.")
        if len(row) != 2:
            raise InvalidCSV(f"Data row {count} must have two columns.")
        sku, quantity = row
        if not re.fullmatch(r"[A-Za-z0-9._-]{1,64}", sku):
            raise InvalidCSV(
                f"Data row {count} needs a valid SKU. Use 1 to 64 characters "
                "from A-Z, a-z, 0-9, dots, dashes or underscores."
            )
        units = int(quantity) if re.fullmatch(r"[0-9]{1,10}", quantity) else None
        if units is None or not 1 <= units <= MAX_INT:
            raise InvalidCSV(
                f"Data row {count} needs a whole quantity from 1 to {MAX_INT:,}."
            )
        totals[sku] += units

    if not totals:
        raise InvalidCSV("Include at least one data row after the header.")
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
        except (ValueError, csv.Error) as error:
            hint = "Check CSV quoting and field lengths."
            if isinstance(error, InvalidCSV):
                hint = str(error)
            db.execute("""
                UPDATE sales_reports SET status = 'failed', failure_hint = %s
                WHERE id = %s
            """, (hint, job_id))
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

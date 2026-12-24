"""Complete one pending comparison, then exit."""

import json
import sqlite3
from contextlib import closing
from itertools import combinations
from math import comb
from pathlib import Path


def compare(control, variant):
    """Count label assignments with at least the observed absolute mean gap."""
    if not (isinstance(control, list) and isinstance(variant, list)
            and 1 <= len(control) == len(variant) <= 12):
        raise ValueError("Use two groups of the same size, 1 to 12 timings each.")
    samples = control + variant
    if any(type(x) is not int or x < 0 for x in samples):
        raise ValueError("Expected nonnegative whole milliseconds.")

    # The groups have equal size, so we can compare sums without rounding.
    gap = abs(sum(control) - sum(variant))
    total = sum(samples)
    extreme = sum(
        abs(2 * sum(group) - total) >= gap
        for group in combinations(samples, len(control))
    )
    return extreme, comb(len(samples), len(control))


def run_one(path):
    with closing(sqlite3.connect(path.as_uri() + "?mode=rw", uri=True)) as db:
        row = db.execute("""
            select id, control_ms, variant_ms from comparisons
            where total is null order by id limit 1
        """).fetchone()
        if row is None:
            return "Idle"

        # Finish the read before starting the calculation. No write lock is held.
        job, control, variant = row
        extreme, total = compare(json.loads(control), json.loads(variant))
        with db:
            saved = db.execute("""
                update comparisons set extreme = ?, total = ?
                where id = ? and control_ms = ? and variant_ms = ? and total is null
            """, (extreme, total, job, control, variant))
            if saved.rowcount != 1:
                raise RuntimeError("Job changed during processing. Check the saved result.")
        return f"Job {job}: {extreme} of {total}"


if __name__ == "__main__":
    print(run_one(Path(__file__).resolve().with_name("jobs.db")))

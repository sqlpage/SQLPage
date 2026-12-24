"""Exercise the SQLite handoff without starting a web server."""

import sqlite3
import unittest
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory

from worker import run_one

ROOT = Path(__file__).resolve().parent


def submit(db, name):
    page = (ROOT / "web/queue.sql").read_text()
    statement = ""
    for line in page.splitlines(keepends=True):
        statement += line
        if sqlite3.complete_statement(statement):
            db.execute(statement, {"experiment": name})
            statement = ""
    db.commit()


class WorkerTest(unittest.TestCase):
    def test_retry_and_changed_sample(self):
        with TemporaryDirectory() as directory:
            path = Path(directory).resolve() / "jobs.db"
            with closing(sqlite3.connect(path)) as db:
                db.executescript((ROOT / "sqlpage/migrations/0001_jobs.sql").read_text())
                submit(db, "unknown")
                self.assertEqual(run_one(path), "Idle")
                submit(db, "cache")
                submit(db, "cache")
                db.execute("""
                    update experiments set control_ms = variant_ms where name = 'cache'
                """)
                submit(db, "cache")

            self.assertEqual(run_one(path), "Job 1: 66610 of 2704156")
            self.assertEqual(run_one(path), "Job 2: 2704156 of 2704156")
            with closing(sqlite3.connect(path)) as db:
                submit(db, "cache")
                results = db.execute("select extreme from comparisons order by id")
                self.assertEqual(results.fetchall(), [(66610,), (2704156,)])
            self.assertEqual(run_one(path), "Idle")


if __name__ == "__main__":
    unittest.main()

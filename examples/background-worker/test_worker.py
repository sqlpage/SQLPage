"""Check the CSV calculation without PostgreSQL or a web server."""

import csv
import unittest

from worker import summarize


class WorkerTest(unittest.TestCase):
    def test_sales_by_sku(self):
        text = '\ufeffsku,quantity\r\n"p.1-A",4\r\nB_2,6\r\np.1-A,3\r\n'
        self.assertEqual(summarize(text), (3, 2, 13, "p.1-A", 7))

    def test_tied_totals_choose_first_sku_alphabetically(self):
        text = "sku,quantity\nZ,7\nA,2\nA,5"
        self.assertEqual(summarize(text), (3, 2, 14, "A", 7))

    def test_totals_can_exceed_one_integer(self):
        text = "sku,quantity\nA,2147483647\nA,1"
        self.assertEqual(summarize(text), (2, 1, 2147483648, "A", 2147483648))

    def test_invalid_files(self):
        for text in ("", "sku,quantity\n", "item,quantity\nA,2"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                summarize(text)

    def test_bad_row_rejects_the_whole_report(self):
        for row in (
            "A", "A,1,2", ",1", "bad sku,1", "a" * 65 + ",1", '"A,1',
            "A,", "A,0", "A,-1", "A,+1", "A,1.5", "A,2147483648",
        ):
            with self.subTest(row=row), self.assertRaises((ValueError, csv.Error)):
                summarize("sku,quantity\nOK,1\n" + row)


if __name__ == "__main__":
    unittest.main()

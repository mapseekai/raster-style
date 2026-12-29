"""Regression tests for the SDK runners' LF-delimited JSON protocol."""
import json
import unittest
from unittest.mock import patch

from conformance import run


class RunnerTest(unittest.TestCase):
    def responses(self, text):
        with patch("conformance.subprocess.run") as process:
            process.return_value.stdout = text.encode("utf-8")
            return run(["test-runner"], [{}, {}])

    def test_unicode_is_data_and_the_last_lf_is_optional(self):
        records = [{"json": "a\u2028b\u2029c\nd"}, {"query": "ok"}]
        text = "\n".join(json.dumps(record, ensure_ascii=False) for record in records)
        for suffix in ("", "\n"):
            self.assertEqual(self.responses(text + suffix), records)

    def test_rejects_missing_extra_blank_and_truncated_records(self):
        for text in ("", "{}\n", "{}\n{}\n{}\n"):
            with self.subTest(text=text), self.assertRaises(AssertionError):
                self.responses(text)
        for text in ("{}\n\n", "{}\n{"):
            with self.subTest(text=text), self.assertRaises(json.JSONDecodeError):
                self.responses(text)


if __name__ == "__main__":
    unittest.main()

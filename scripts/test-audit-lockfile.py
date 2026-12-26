# SPDX-License-Identifier: Apache-2.0
import io
import runpy
import unittest
from contextlib import redirect_stderr
from pathlib import Path

check_report = runpy.run_path(Path(__file__).with_name("audit-lockfile.py"))["check_report"]


class DependencyReview(unittest.TestCase):
    def setUp(self):
        self.issue = {
            "advisory": {"id": "RUSTSEC-2023-0071", "title": "reviewed example"},
            "package": {"name": "rsa", "version": "0.10.0-rc.18"},
        }
        self.packages = [
            {"name": name, "dependencies": ["rsa"]}
            for name in ("scoplen-client-core", "russh", "ssh-key")
        ]
        self.report = {"vulnerabilities": {"count": 1, "found": True, "list": [self.issue]}}

    def test_clean_lockfile_and_existing_exception(self):
        check_report({"vulnerabilities": {"count": 0, "found": False, "list": []}}, 0, [])
        with redirect_stderr(io.StringIO()) as log:
            check_report(self.report, 1, self.packages)
        self.assertIn("RUSTSEC-2023-0071", log.getvalue())

    def test_unreviewed_advisory_or_version(self):
        for field, value in (("advisory", {"id": "unknown"}), ("package", {"version": "next"})):
            with self.subTest(field=field), redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                other = {**self.issue, field: {**self.issue[field], **value}}
                report = {"vulnerabilities": {"count": 2, "found": True, "list": [self.issue, other]}}
                check_report(report, 1, self.packages)

    def test_new_dependency_path(self):
        self.packages.append({"name": "other", "dependencies": ["rsa 0.10.0-rc.18"]})
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            check_report(self.report, 1, self.packages)

    def test_partial_report_or_abnormal_exit(self):
        with self.assertRaises(SystemExit):
            check_report(self.report, 2, self.packages)
        self.report["vulnerabilities"]["count"] = 2
        with self.assertRaises(SystemExit):
            check_report(self.report, 1, self.packages)


if __name__ == "__main__":
    unittest.main()

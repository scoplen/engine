# SPDX-License-Identifier: Apache-2.0
"""Check every locked dependency, including tests and inactive platform paths."""

import json
import subprocess
import sys
import tomllib
from pathlib import Path


def check_report(report, status, packages):
    findings = report["vulnerabilities"]
    issues = findings["list"]
    if (
        findings["count"] != len(issues)
        or findings["found"] != bool(issues)
        or status != int(bool(issues))
    ):
        raise SystemExit("Incomplete cargo audit result")

    # Bound the existing deny.toml exception to the reviewed SSH dependency paths.
    for issue in issues:
        package = issue["package"]
        finding = issue["advisory"]["id"], package["name"], package["version"]
        print(*finding, issue["advisory"]["title"], file=sys.stderr)
        if finding != ("RUSTSEC-2023-0071", "rsa", "0.10.0-rc.18"):
            raise SystemExit("Unreviewed advisory")
        parents = {
            entry["name"]
            for entry in packages
            if any(dep.split()[0] == "rsa" for dep in entry.get("dependencies", []))
        }
        if parents != {"scoplen-client-core", "russh", "ssh-key"}:
            raise SystemExit(f"Review changed RSA dependencies: {sorted(parents)}")


if __name__ == "__main__":
    audit = subprocess.run(["cargo", "audit", "--json"], stdout=subprocess.PIPE)
    with Path("Cargo.lock").open("rb") as lock:
        check_report(json.loads(audit.stdout), audit.returncode, tomllib.load(lock)["package"])

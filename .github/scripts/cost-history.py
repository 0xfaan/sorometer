#!/usr/bin/env python3
"""Appends one sorometer report to a cost history file.

    cost-history.py REPORT HISTORY --sha SHA --date DATE [--subject TEXT]

HISTORY is a JSON file holding {"commits": [...]}, oldest first. Each entry
keeps the commit and, for every call in the report, its CPU instructions and
total fee. The file is created if it does not exist.

Uses only the Python standard library.
"""

import argparse
import json
import pathlib


def entry(report, sha, date, subject):
    calls = {}
    for m in report["measurements"]:
        calls[m["name"]] = {
            "instructions": m["resources"]["instructions"],
            "fee": m["fee"]["total"],
        }
    return {"sha": sha, "date": date, "subject": subject, "calls": calls}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("report", type=pathlib.Path)
    parser.add_argument("history", type=pathlib.Path)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--date", required=True, help="ISO 8601 commit date")
    parser.add_argument("--subject", default="", help="first line of the commit message")
    args = parser.parse_args()

    report = json.loads(args.report.read_text())
    history = {"commits": []}
    if args.history.exists():
        history = json.loads(args.history.read_text())

    history["commits"].append(entry(report, args.sha, args.date, args.subject))

    args.history.parent.mkdir(parents=True, exist_ok=True)
    args.history.write_text(json.dumps(history, indent=1) + "\n")
    print(f"{args.history}: {len(history['commits'])} commits")


if __name__ == "__main__":
    main()

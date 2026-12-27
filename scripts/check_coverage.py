#!/usr/bin/env python3
"""Validate complete LCOV line totals. Missing measurement is not a passing gate."""
from __future__ import annotations

import sys
from pathlib import Path

MAX_REPORT_BYTES = 20 * 1024 * 1024
THRESHOLD_PERCENT = 80


def line_totals(text: str) -> tuple[int, int]:
    """Reject truncated, contradictory, duplicate-source or unmeasured reports."""
    found = hit = 0
    source: str | None = None
    totals: dict[str, int] = {}
    seen: set[str] = set()
    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("SF:"):
            name = line[3:]
            if source is not None or not name or name in seen:
                raise ValueError("Invalid or duplicate LCOV source record")
            source = name
            seen.add(name)
            totals = {}
        elif line.startswith(("LF:", "LH:")):
            key, value = line.split(":", 1)
            if source is None or key in totals or not value.isascii() or not value.isdecimal():
                raise ValueError("Invalid or duplicate LCOV line total")
            totals[key] = int(value)
        elif line == "end_of_record":
            if source is None or set(totals) != {"LF", "LH"}:
                raise ValueError("LCOV source record has no complete line totals")
            if totals["LH"] > totals["LF"]:
                raise ValueError("Covered lines exceed instrumented lines")
            found += totals["LF"]
            hit += totals["LH"]
            source = None
            totals = {}
    if source is not None or found == 0:
        raise ValueError("Coverage is incomplete or has no instrumented lines")
    return found, hit


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: check_coverage.py <fresh-lcov.info>", file=sys.stderr)
        return 2
    try:
        path = Path(sys.argv[1])
        if path.stat().st_size > MAX_REPORT_BYTES:
            raise ValueError("Coverage report exceeds the bounded reader limit")
        found, hit = line_totals(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, ValueError) as error:
        print(f"Coverage NOT VERIFIED: {error}", file=sys.stderr)
        return 2
    percentage = 100 * hit / found
    print(f"Line coverage: {percentage:.2f}% ({hit}/{found}); required {THRESHOLD_PERCENT}%")
    return 0 if 100 * hit >= THRESHOLD_PERCENT * found else 1


if __name__ == "__main__":
    raise SystemExit(main())

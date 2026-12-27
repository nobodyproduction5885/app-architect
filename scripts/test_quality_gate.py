#!/usr/bin/env python3
"""Executable shell/LCOV regressions. Cargo fixtures do not qualify the Rust app."""
from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from check_coverage import line_totals

SCRIPTS = Path(__file__).resolve().parent


def record(found: str = "10", hit: str = "8", source: str = "src/lib.rs") -> str:
    return f"SF:{source}\nLF:{found}\nLH:{hit}\nend_of_record\n"


class CoverageTests(unittest.TestCase):
    def test_weighted_totals(self) -> None:
        self.assertEqual(line_totals(record() + record("90", "81", "src/main.rs")), (100, 89))

    def test_invalid_reports(self) -> None:
        for report in ("", "cargo test: 50 passed", record("0", "0"),
                       record("10", "11"), record("10", "-1"), record("1.5", "1"),
                       record().replace("end_of_record\n", ""), record() + record(),
                       "LF:10\nLH:10\nend_of_record\n", "SF:src/lib.rs\nLF:1\nend_of_record\n",
                       record().replace("LH:8", "LF:10\nLH:8")):
            with self.subTest(report=report), self.assertRaises(ValueError):
                line_totals(report)

    def test_cli_threshold_and_missing_input(self) -> None:
        with tempfile.TemporaryDirectory(prefix="architect-coverage-") as directory:
            path = Path(directory) / "lcov.info"
            for hits, expected in (("8", 0), ("7", 1)):
                path.write_text(record("10", hits), encoding="utf-8")
                result = subprocess.run([os.sys.executable, str(SCRIPTS / "check_coverage.py"), str(path)], capture_output=True)
                self.assertEqual(result.returncode, expected, result.stderr)
            path.unlink()
            result = subprocess.run([os.sys.executable, str(SCRIPTS / "check_coverage.py"), str(path)], capture_output=True)
            self.assertEqual(result.returncode, 2)


@unittest.skipUnless(shutil.which("bash"), "Bash required for actual shell orchestration tests")
class GateTests(unittest.TestCase):
    def run_gate(self, mode: str) -> tuple[subprocess.CompletedProcess[str], str, str]:
        with tempfile.TemporaryDirectory(prefix="architect-gate-") as directory:
            root = Path(directory) / "fixture"
            scripts = root / "scripts"
            scripts.mkdir(parents=True)
            for name in ("ci_quality_gate.sh", "coverage_report.sh", "dev_check.sh", "check_coverage.py"):
                shutil.copyfile(SCRIPTS / name, scripts / name)
            bin_dir = root / "bin"
            bin_dir.mkdir()
            cargo = bin_dir / "cargo"
            cargo.write_text('''#!/usr/bin/env bash
set -eu
printf '%s|%s\\n' "$PWD" "$*" >> "$CALL_LOG"
case "$1" in
  audit) if [ "${2:-}" = --version ]; then [ "$MODE" != missing-audit ]; else [ "$MODE" != audit-fails ]; fi ;;
  --list) if [ "$MODE" != missing-coverage ]; then echo '    llvm-cov build coverage'; fi ;;
  test) [ "$MODE" != tests-fail ] ;;
  llvm-cov)
    [ "$MODE" != coverage-fails ] || exit 1
    [ "$MODE" != no-output ] || exit 0
    while [ "$1" != --output-path ]; do shift; done; shift
    hits=8; [ "$MODE" != low-coverage ] || hits=7
    printf 'SF:src/lib.rs\\nLF:10\\nLH:%s\\nend_of_record\\n' "$hits" > "$1" ;;
esac
''', encoding="utf-8")
            cargo.chmod(0o755)
            coverage = root / "coverage"
            coverage.mkdir()
            (coverage / "lcov.info").write_text(record("10", "10"), encoding="utf-8")
            log = root / "calls.txt"
            env = dict(os.environ, PATH=str(bin_dir) + os.pathsep + os.environ.get("PATH", ""), MODE=mode, CALL_LOG=str(log))
            result = subprocess.run(["bash", str(scripts / "ci_quality_gate.sh")], cwd=directory, env=env, capture_output=True, text=True, timeout=20)
            calls = log.read_text(encoding="utf-8") if log.exists() else ""
            for line in calls.splitlines():
                self.assertEqual(line.split("|", 1)[0], str(root))
            return result, calls, (coverage / "lcov.info").read_text(encoding="utf-8")

    def test_complete_measured_gate(self) -> None:
        result, calls, report = self.run_gate("pass")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("80.00%", result.stdout)
        self.assertIn("fmt --all --check", calls)
        self.assertEqual(report, record())

    def test_missing_tools_are_blocked_not_passed(self) -> None:
        for mode in ("missing-audit", "missing-coverage"):
            with self.subTest(mode=mode):
                result, _, _ = self.run_gate(mode)
                self.assertEqual(result.returncode, 2, result.stderr)

    def test_failure_and_stale_report_cannot_pass(self) -> None:
        for mode in ("audit-fails", "tests-fail", "coverage-fails", "low-coverage", "no-output"):
            with self.subTest(mode=mode):
                result, _, report = self.run_gate(mode)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("Quality gate passed", result.stdout)
                self.assertEqual(report, record("10", "10"))


if __name__ == "__main__":
    unittest.main(verbosity=2)

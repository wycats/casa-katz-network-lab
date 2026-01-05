#!/usr/bin/env python3
"""Generate a single markdown report from Omada CSV exports."""

from __future__ import annotations

import argparse
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def run(cmd: list[str]) -> None:
    p = subprocess.run(cmd, text=True)
    if p.returncode != 0:
        raise SystemExit(p.returncode)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--report-summary", type=Path, required=True, help="Path to Report Summary CSV")
    ap.add_argument("--site-alert", type=Path, required=True, help="Path to SiteAlert CSV")
    ap.add_argument("--out-dir", type=Path, default=ROOT / "data" / "derived", help="Output directory")
    args = ap.parse_args()

    out = args.out_dir
    out.mkdir(parents=True, exist_ok=True)

    run([
        sys.executable, str(ROOT / "scripts" / "parse_report_summary.py"),
        str(args.report_summary),
        "--out-json", str(out / "report_summary.json"),
        "--out-md", str(out / "report_summary.md"),
    ])

    run([
        sys.executable, str(ROOT / "scripts" / "parse_site_alerts.py"),
        str(args.site_alert),
        "--out-md", str(out / "site_alerts.md"),
    ])

    index = out / "index.md"
    index.write_text(
        "# Casa Katz — Generated Reports\n\n"
        "- report_summary.md\n"
        "- site_alerts.md\n",
    )
    print(f"Wrote {index}")


if __name__ == "__main__":
    main()

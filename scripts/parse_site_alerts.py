#!/usr/bin/env python3
"""Parse Omada SiteAlert CSV into a timeline and summary."""

from __future__ import annotations

import argparse
from pathlib import Path
import pandas as pd


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input_csv", type=Path, help="SiteAlert CSV")
    ap.add_argument("--out-md", type=Path, default=None, help="Write markdown timeline")
    args = ap.parse_args()

    df = pd.read_csv(args.input_csv)
    df.columns = [c.strip() for c in df.columns]

    if "TIME" in df.columns:
        df["TIME"] = pd.to_datetime(df["TIME"], errors="coerce")

    if args.out_md:
        args.out_md.parent.mkdir(parents=True, exist_ok=True)
        lines = []
        lines.append(f"# Site Alerts — {args.input_csv.name}")
        lines.append("")
        lines.append(f"Rows: **{len(df)}**")
        lines.append("")
        if "TIME" in df.columns:
            df = df.sort_values(by="TIME", ascending=True)
        for _, row in df.iterrows():
            t = row.get("TIME", "")
            typ = row.get("LOG TYPE", "")
            content = row.get("CONTENT", "")
            lines.append(f"- {t}: **{typ}** — {content}")
        args.out_md.write_text("\n".join(lines) + "\n")

    if "LOG TYPE" in df.columns:
        print(df["LOG TYPE"].value_counts(dropna=False).to_string())


if __name__ == "__main__":
    main()

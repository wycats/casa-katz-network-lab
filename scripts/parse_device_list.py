#!/usr/bin/env python3
"""Parse Omada 'Device List' XLSX export to a normalized inventory JSON/markdown."""

from __future__ import annotations

import argparse
from pathlib import Path
import json
import pandas as pd


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input_xlsx", type=Path, help="DeviceList XLSX export")
    ap.add_argument("--out-json", type=Path, default=None)
    ap.add_argument("--out-md", type=Path, default=None)
    args = ap.parse_args()

    df = pd.read_excel(args.input_xlsx)
    df.columns = [c.strip() for c in df.columns]

    keep_cols = [c for c in [
        "DEVICE NAME","MODEL","VERSION","MAC ADDRESS","IP ADDRESS","STATUS",
        "UPLINK DEVICE","UPLINK DEVICE PORT","SPEED","DUPLEX","CLIENTS","UPTIME"
    ] if c in df.columns]
    view = df[keep_cols].copy()

    rows = view.to_dict(orient="records")

    if args.out_json:
        args.out_json.parent.mkdir(parents=True, exist_ok=True)
        args.out_json.write_text(json.dumps(rows, indent=2, default=str))

    if args.out_md:
        args.out_md.parent.mkdir(parents=True, exist_ok=True)
        lines = [f"# Device Inventory — {args.input_xlsx.name}", ""]
        for r in rows:
            lines.append(f"- **{r.get('DEVICE NAME','?')}** ({r.get('MODEL','?')}) — {r.get('IP ADDRESS','?')} — {r.get('STATUS','?')} — MAC {r.get('MAC ADDRESS','?')}")
        args.out_md.write_text("\n".join(lines) + "\n")

    print(f"Parsed {len(rows)} devices")


if __name__ == "__main__":
    main()

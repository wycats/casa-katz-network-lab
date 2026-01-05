#!/usr/bin/env python3
"""Parse Omada 'Report Summary' export (multi-section CSV) into JSON and markdown."""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Dict, List

import pandas as pd
import io


@dataclass(frozen=True)
class Section:
    name: str
    header: str
    rows: List[str]


def split_sections(lines: List[str]) -> List[Section]:
    sections: List[Section] = []
    i = 0
    while i < len(lines):
        name = lines[i].strip()
        if not name:
            i += 1
            continue

        if i + 1 >= len(lines):
            break

        header = lines[i + 1].strip()
        rows: List[str] = []
        j = i + 2
        while j < len(lines) and lines[j].strip() != "":
            rows.append(lines[j])
            j += 1

        sections.append(Section(name=name, header=header, rows=rows))
        i = j + 1

    return sections


def section_to_df(section: Section) -> pd.DataFrame:
    text = "\n".join([section.header] + section.rows)
    return pd.read_csv(io.StringIO(text))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input_csv", type=Path, help="Omada Report Summary CSV")
    ap.add_argument("--out-json", type=Path, default=None, help="Write parsed sections to JSON")
    ap.add_argument("--out-md", type=Path, default=None, help="Write a human-readable markdown summary")
    args = ap.parse_args()

    lines = args.input_csv.read_text(errors="replace").splitlines()
    sections = split_sections(lines)

    dfs: Dict[str, pd.DataFrame] = {}
    parsed: Dict[str, Dict] = {}

    for s in sections:
        df = section_to_df(s)
        dfs[s.name] = df
        parsed[s.name] = {
            "columns": list(df.columns),
            "rows": df.to_dict(orient="records"),
        }

    if args.out_json:
        args.out_json.parent.mkdir(parents=True, exist_ok=True)
        args.out_json.write_text(json.dumps(parsed, indent=2, default=str))

    if args.out_md:
        args.out_md.parent.mkdir(parents=True, exist_ok=True)

        md: List[str] = []
        md.append(f"# Omada Report Summary — {args.input_csv.name}")
        md.append("")

        ov = dfs.get("overview Summary")
        if ov is not None and len(ov) >= 1:
            r = ov.iloc[0].to_dict()
            md.append("## Overview")
            md.append(f"- Total devices: **{r.get('total Devices', 'n/a')}**")
            md.append(
                f"- Clients: **{r.get('total Clients', 'n/a')}** "
                f"(wired **{r.get('wired Clients', 'n/a')}**, wireless **{r.get('wireless Clients', 'n/a')}**)"
            )
            md.append(
                f"- Total traffic: **{r.get('total Traffic', 'n/a')}** "
                f"(wired **{r.get('wired Traffic', 'n/a')}**, wireless **{r.get('wireless Traffic', 'n/a')}**)"
            )
            md.append("")

        ct = dfs.get("clientTraffic")
        if ct is not None and len(ct) >= 1:
            r = ct.iloc[0].to_dict()
            md.append("## Wireless band distribution (clientTraffic section)")
            md.append(f"- 2.4GHz clients: **{r.get('2.4G clients num', 'n/a')}** (traffic **{r.get('2.4G clients traffic', 'n/a')}**)")
            md.append(f"- 5GHz clients: **{r.get('5G clients num', 'n/a')}** (traffic **{r.get('5G clients traffic', 'n/a')}**)")
            md.append(f"- 6GHz clients: **{r.get('6G clients num', 'n/a')}** (traffic **{r.get('6G clients traffic', 'n/a')}**)")
            md.append("")

        args.out_md.write_text("\n".join(md) + "\n")

    print(f"Parsed {len(sections)} sections from {args.input_csv}")


if __name__ == "__main__":
    main()

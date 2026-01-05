# Casa Katz Omada Lab

A sustainable, version-controlled place for network design docs and lightweight scripts.

## Quick start

(Optional) create a virtualenv and install deps:

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
```

Generate reports from the exports in `data/raw/`:

```bash
python3 scripts/build_report.py \
  --report-summary "data/raw/CasaKatz_Report_Summary_Casa+Katz_2026-01-05-14-16.csv" \
  --site-alert "data/raw/SiteAlert_2026-01-05-14-16_Casa Katz_1.csv"
```

Outputs land in `data/derived/`.

## Repo workflow (suggested)
- Put new Omada exports into `data/raw/` (date-stamped).
- Run the report task (VS Code task or CLI).
- Write findings + the next action in `docs/omada/changes/YYYY-MM-DD_short-title.md`.

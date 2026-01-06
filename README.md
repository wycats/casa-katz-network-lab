# Casa Katz Omada Lab

A sustainable, version-controlled place for network design docs and lightweight scripts.

## Quick start

Install dependencies:

```bash
pnpm install
```

Generate reports from the exports in `data/raw/`:

```bash
node scripts/build_report.mjs \
  --report-summary "data/raw/CasaKatz_Report_Summary_Casa+Katz_2026-01-05-14-16.csv" \
  --site-alert "data/raw/SiteAlert_2026-01-05-14-16_Casa Katz_1.csv"
```

Outputs land in `data/derived/`.

## Repo workflow (suggested)

- Put new Omada exports into `data/raw/` (date-stamped).
- Run the report task (VS Code task or CLI).
- Write findings + the next action in `docs/omada/changes/YYYY-MM-DD_short-title.md`.

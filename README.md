# Casa Katz Network Lab

A version-controlled lab notebook for home network management—design docs, automation scripts, and Home Assistant integration.

## Quick start

Install dependencies:

```bash
pnpm install
```

Generate reports from the exports in `data/raw/`:

```bash
node scripts/build_report.ts \
  --report-summary "data/raw/CasaKatz_Report_Summary_Casa+Katz_2026-01-05-14-16.csv" \
  --site-alert "data/raw/SiteAlert_2026-01-05-14-16_Casa Katz_1.csv"
```

Outputs land in `data/derived/`.

## Project structure

```
packages/
  network/          # Shared utilities (@workspace/network)
  ha-client/        # (planned) Home Assistant WebSocket client
scripts/            # CLI tools for parsing exports (@workspace/scripts)
data/
  raw/              # Date-stamped Omada exports (CSV/XLSX)
  derived/          # Generated reports (markdown + JSON)
docs/
  omada/            # Change notes, investigations, integration plans
  research/         # Vendor API research (HA, Omada, Synology)
```

## Vision

This repo is evolving toward **Home Assistant integration**:

1. **Phase 1**: TypeScript client for HA's WebSocket API
2. **Phase 2**: HA add-on (Docker container) for scheduled reports
3. **Phase 3**: Custom dashboard cards for network visualization
4. **Phase 4**: (If needed) Thin Python integration wrapper

See [VISION.md](VISION.md) for the full roadmap and [docs/research/home-assistant/](docs/research/home-assistant/) for HA integration research.

## Repo workflow

- Put new Omada exports into `data/raw/` (date-stamped).
- Run the report task (VS Code task or CLI).
- Write findings + the next action in `docs/omada/changes/YYYY-MM-DD_short-title.md`.

## Development

```bash
pnpm typecheck   # Type checking
pnpm lint        # ESLint with strict TypeScript rules
```

Pre-commit and pre-push hooks are managed by [lefthook](https://github.com/evilmartians/lefthook).

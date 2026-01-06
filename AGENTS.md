# AGENTS.md — Casa Katz Network Lab

## Purpose

This repository is a **version-controlled home network lab notebook** for:

- Omada configuration/design docs
- Home Assistant + Synology integration notes
- Small scripts for extracting insights from Omada exports (CSVs) and producing readable reports

## Rules

- **Never commit** sensitive controller exports (e.g. `.cfg`, backup bundles, VPN keys, SSID passwords).
- Put raw, shareable exports in `data/raw/`.
- Generated outputs go in `data/derived/` and should be reproducible by scripts.
- Prefer **documented, reversible changes**: for each network change, add a short note in `docs/omada/changes/`.

## Common tasks

- Parse Omada report summary CSV into structured JSON + markdown.
- Parse Site Alerts CSV into an incident timeline.
- Generate a single status report for a given export timestamp.

## Style

- Keep scripts small and composable.
- Use `commander` with clear help text.
- Print both human-readable and machine-readable outputs (markdown + JSON).

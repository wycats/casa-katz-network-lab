# VISION — Casa Katz Network Lab

## Purpose

This repository exists to make home network management **sustainable, discoverable, and reversible**. Instead of repeating research, relying on memory, or losing change history in the Omada controller, we maintain:

- **A version-controlled lab notebook** for network design decisions, investigations, and change logs
- **Reproducible scripts** that transform Omada exports (CSVs/XLSX) into human-readable insights
- **A central knowledge base** for integrations (Home Assistant, Synology, VPN, VLAN segmentation)

This is not infrastructure-as-code for the controller itself—it's the **persistent memory and reasoning layer** around ephemeral UI state.

---

## Architecture

- `data/raw/` — date-stamped, shareable exports (CSV/XLSX)
- `scripts/` — small, composable Node.js CLIs (see `package.json` `bin` entries)
- `data/derived/` — generated markdown + JSON reports (reproducible from raw exports)
- `docs/omada/` — integration plans, investigations, and change notes
- `docs/research/` — vendor research notes used to inform changes and scripts

---

## Non-Goals

**We do NOT commit:**

- Sensitive controller exports (`.cfg` bundles, backup files, VPN keys, SSID passwords)
- Personally identifiable information (client hostnames, MAC→person mappings beyond what's needed for debugging)
- Full device configs that include secrets

**We do NOT automate:**

- Live configuration changes to Omada or Synology by default (manual changes stay manual; this repo documents them)
- Production changes without validation (every change gets a note in `docs/omada/changes/`)

**Boundaries:**

- Safe-to-share exports only: Report Summaries, Site Alerts, anonymized device lists
- Derived outputs (`data/derived/`) must be reproducible from raw inputs and scripts

---

## Principles

1. **Reproducible outputs**: Everything in `data/derived/` should be regeneratable from `data/raw/`.
2. **Composable scripts**: Small, single-purpose Node.js scripts with clear CLI help text.
3. **Documented changes**: Network changes get a short note in `docs/omada/changes/` (goal, change, validation, rollback).
4. **Investigations as artifacts**: When something breaks, capture the timeline and hypotheses in `docs/omada/investigations/`.
5. **Decisions have a home**: Significant choices (VLAN plan, firewall philosophy, mDNS strategy) live in ADRs.
6. **Date-stamped exports**: Raw exports include timestamps in filenames; never overwrite history.
7. **Low-friction contributions**: Templates + simple structure make it easy to add notes and regenerate reports.

---

## Near-Term Roadmap

### Foundation (already in place)

- Parse Report Summary exports → structured JSON + markdown
- Parse Site Alerts exports → incident timeline
- Templates for change notes and ADRs
- First investigation workflow (e.g. switch disconnect timeline)

### Next: Home Assistant as Integration Hub

This repo is evolving toward **Home Assistant integration**. HA already runs an Omada integration that exposes devices, clients, and controller state as entities. Instead of parsing manual CSV exports, we'll query HA's API.

**Phase 1: HA API Client** (`packages/ha-client/`)

- TypeScript WebSocket client for HA
- Query Omada entities in real-time
- Subscribe to state changes (device offline, new clients, alerts)

**Phase 2: HA Add-on**

- Package report generator as a Docker-based HA add-on
- Run on schedule, output to `/share/network-lab/`
- Written in TypeScript or Rust (add-ons are language-agnostic)

**Phase 3: Custom Dashboard Cards**

- Network topology visualization card (TypeScript + Lit)
- Device health overview
- Bandwidth and alert monitoring

**Phase 4: (If needed) Thin Python Wrapper**

- Only if we need custom HA entities not in the Omada integration
- Python integration that delegates to our TS/Rust add-on

### Later

- **VLAN segmentation**: define VLAN plan, document firewall rules, record each migration in change notes
- **Device inventory**: normalize device export into a stable inventory artifact (model/firmware/uplink)
- **Synology integration**: backups, snapshots, Surveillance Station routing considerations

### Language Philosophy

- **Prefer TypeScript** for scripts, API clients, and add-ons
- **Prefer Rust** for performance-critical add-on components or WASM modules
- **Python only when required** (HA custom integrations have no alternative, but we minimize Python surface area)

---

## How to Contribute

### Add a lab note or investigation

- Put it under the appropriate `docs/` folder:
  - `docs/omada/changes/` — changes made in the Omada UI
  - `docs/omada/investigations/` — troubleshooting timelines
  - `docs/research/` — vendor-specific research
- Use `YYYY-MM-DD_short-title.md`.
- Start from templates in `docs/templates/`.

### Add a new export and regenerate derived outputs

- Save exports into `data/raw/` with a timestamped filename.
- Run `pnpm exec omada-build-report ...` (or the VS Code task) to update `data/derived/`.

---

## Getting Started

- See README.md for the quick start.
- See AGENTS.md for repository rules.

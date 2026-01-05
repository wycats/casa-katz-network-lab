# Casa Katz Network Lab — Overview

This repo is the “permanent home” for:
- design documents (VLAN plan, SSIDs, port profiles)
- investigation notes (why did a device disconnect? why is 2.4GHz busy?)
- scripts that turn Omada exports into useful artifacts

## Current highlights from latest exports (2026-01-05 14:16)
- Total clients: **98** (wired **11**, wireless **87**)
- Wireless band client counts:
  - 2.4GHz: **52**
  - 5GHz: **42**
  - 6GHz: **1**
- Total traffic: **32.88 GB** (wired **4.88 GB**, wireless **28.0 GB**)
- Alerts observed:
  - 2026-01-05 08:13–08:14: Two switches reported disconnected (see `data/raw/SiteAlert_...csv`)

## Repo map
- `docs/` — design docs and investigation logs
- `data/raw/` — raw exports that are safe to keep
- `data/derived/` — generated reports, JSON, timelines
- `scripts/` — parsers and report generators

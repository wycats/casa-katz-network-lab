# Synology automation research

## What we want to automate

- **Extract information** (health, storage, network, cameras, backups) for dashboards and troubleshooting.
- **Safely automate changes** (scheduled maintenance, backups, limited administrative actions) with clear audit trails.

## Data extraction options

### 1) Home Assistant Synology DSM integration (turnkey monitoring)

Home Assistant’s Synology DSM integration exposes a wide set of sensors (CPU/memory/network/disks/volumes) and some control primitives.

Notable behaviors/caveats:

- Default polling interval is **15 minutes**.
- Some entities (e.g., cameras / Surveillance Station “home mode” toggle) can fetch every **30 seconds**.
- It recommends using a dedicated user and notes the API permissions model: the user needs **administrator rights** for core integration functions.
- It can use **File Station as a backup location** (no need to mount a network drive), and can create directories for a new backup path.

Source: https://www.home-assistant.io/integrations/synology_dsm/

How this can help this repo:

- Use HA as the “collector” for near-real-time NAS status.
- Drive incident timelines (disk warnings, uptime drops) that then get written up under `docs/`.

### 2) Synology “DSM WebAPI” (programmatic data access)

Synology exposes a set of HTTP APIs (commonly called the DSM WebAPI) that many tools and libraries wrap.

A practical way to explore scope (with citations) is to start from the “official references” links collected by the `py-synologydsm-api` project. Those include PDFs for:

- File Station API
- Download Station API
- Surveillance Station API
- Virtual Machine Manager API

Source (list of official PDF links): https://raw.githubusercontent.com/mib1185/py-synologydsm-api/master/README.md

### 3) SSH + CLI + system tools (when API is insufficient)

Where DSM WebAPI doesn’t cover a need (or permissions are too coarse), SSH access and command-line tooling can be used—but this should be treated as “last resort” automation.

## Configuration automation options

### 1) DSM Task Scheduler (official, auditable automation)

DSM includes Task Scheduler, which can run scripts on a schedule or triggered by events.

Capabilities called out in the DSM help:

- Scheduled tasks: run at a specific time/interval.
- Triggered tasks: run before/after certain events (may require pre-tasks).
- Task types include **User-defined script**, **Service start/stop**, and other system operations.
- Can email run details; can save output results to a folder.

Source: https://kb.synology.com/en-global/DSM/help/DSM/AdminCenter/system_taskscheduler

### 2) Home Assistant controls (safe “high level” actions)

The Synology DSM integration includes buttons for **reboot** and **shutdown**, plus Surveillance Station “home mode” switch and camera entities.

Source: https://www.home-assistant.io/integrations/synology_dsm/

### 3) DSM WebAPI for specific subsystems

Many subsystems are automatable via WebAPI (FileStation uploads/downloads, Surveillance Station camera snapshots, etc.).

The `py-synologydsm-api` README contains example flows and links to official API PDFs.

Source: https://raw.githubusercontent.com/mib1185/py-synologydsm-api/master/README.md

## Practical recommendations for _this_ repository

- Prefer HA integration + DSM Task Scheduler for most automation:
  - HA = state collection + notifications.
  - Task Scheduler = running a controlled script with logs/output.
- If using DSM WebAPI directly:
  - use a dedicated user,
  - restrict its access as much as possible (but note HA’s admin-rights requirement),
  - store secrets outside git (env vars, secret manager),
  - write change notes for anything that alters state.

## Sources

- Home Assistant Synology DSM integration: https://www.home-assistant.io/integrations/synology_dsm/
- Synology DSM Task Scheduler docs: https://kb.synology.com/en-global/DSM/help/DSM/AdminCenter/system_taskscheduler
- `py-synologydsm-api` (examples + official API PDF links): https://raw.githubusercontent.com/mib1185/py-synologydsm-api/master/README.md

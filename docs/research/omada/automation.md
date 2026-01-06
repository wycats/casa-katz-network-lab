# Omada automation research

## What we want to automate

- **Extract information** (clients, devices, alerts, topology-ish signals) for reporting and troubleshooting.
- **Make small, reversible configuration changes** (e.g., toggle settings, PoE port control) when it’s clearly safe.

This repo’s bias should stay aligned with `AGENTS.md`: safe-to-share artifacts, reproducible derived outputs, and “document changes even if they’re done manually.”

## Data extraction options

### 1) Use Home Assistant as the “API client”

Home Assistant’s TP-Link Omada integration already does controller login + polling and surfaces device/client state.

- Requires **local Omada controller** (OC200/OC300/Software Controller); **cloud SaaS not supported**.
- Recommends a **dedicated controller account** for HA.
- Notes: local account login, and **don’t enable 2FA** for that local account or HA can’t log in.
- Polling defaults to **5 minutes**; can be customized.

Source: Home Assistant TP-Link Omada integration docs: https://www.home-assistant.io/integrations/tplink_omada/

How this can help this repo:

- Treat HA as the “collector” (clients, device status, sensors) and export data via HA’s APIs/webhooks into `data/raw/`.
- Use HA automations for “offline alerts” and incident timelines, then store the timeline write-up in `docs/omada/investigations/`.

### 2) Use the (mostly) unofficial controller API directly

There is community work documenting / wrapping the Omada controller API.

- `ghaberek/omada-api` is a Python wrapper that states it covers the minimum to “log in, get site settings, push site settings, and log out,” and links to TP-Link community-posted “API Document” threads for specific controller versions.

Source: https://raw.githubusercontent.com/ghaberek/omada-api/master/README.md

Versioning caveat:

- Those API docs are often tied to specific controller versions (the wrapper links to multiple versioned “API Document” posts). Expect churn across major controller releases.

### 3) Mine controller “exports” (what this repo already does)

Continue using the controller’s export/report functions to generate CSV/XLSX and parse them with Node scripts.

This is currently the most stable + lowest-risk approach for “information extraction” because it doesn’t depend on undocumented endpoints.

Supporting source (controller support portal + release notes/KB taxonomy):

- The Omada Software Controller support portal shows documents, downloads, KB, and tags including **API**.

Source: https://support.omadanetworks.com/us/product/omada-software-controller/

### 4) Forum/KB as a discovery channel

TP-Link’s business community forum has an **API** tag, and the controller forum landing page makes it easy to find API-related posts and release notes.

Source: https://community.tp-link.com/en/business/forum/582

## Configuration automation options

### 1) Home Assistant actions + entities

HA exposes “basic configuration and status” of Omada devices.

Highlights from the integration docs:

- Switches: per-port PoE enable/disable on supported switches.
- Gateways: WAN/LAN port connectivity sensors, WAN connect/disconnect switches.
- Action: `tplink_omada.reconnect_client` for forcing a Wi‑Fi client reconnect.

Source: https://www.home-assistant.io/integrations/tplink_omada/

### 2) Direct controller API (use sparingly)

The existence of `setSiteSettings`-style flows in community wrappers suggests some settings changes can be scripted, but this should stay “opt-in” and be backed by a change note in `docs/omada/changes/`.

Source: https://raw.githubusercontent.com/ghaberek/omada-api/master/README.md

## Practical recommendations for _this_ repository

- Prefer **exports → parsers → markdown+json** for routine reporting.
- Use HA integration as the path to “near real-time” client/device state without building/maintaining an Omada API client.
- If direct API automation is pursued, keep it:
  - narrowly scoped (one action per script),
  - explicitly version-pinned to a controller major/minor,
  - documented with rollback + validation steps.

## Sources

- Home Assistant TP-Link Omada integration: https://www.home-assistant.io/integrations/tplink_omada/
- TP-Link Omada controller forum (API-tagged threads / release notes): https://community.tp-link.com/en/business/forum/582
- Omada Software Controller support portal: https://support.omadanetworks.com/us/product/omada-software-controller/
- Community Omada API wrapper + links to versioned API docs: https://raw.githubusercontent.com/ghaberek/omada-api/master/README.md

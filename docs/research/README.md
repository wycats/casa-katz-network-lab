# Research notes

Vendor-specific notes on automation approaches.

## Index

- [Home Assistant integration paths](home-assistant/integration-paths.md) — REST/WebSocket API, add-ons, custom cards, language options
- [Omada automation](omada/automation.md) — controller API options, Home Assistant integration, export parsing
- [Synology automation](synology/automation.md) — DSM WebAPI, Task Scheduler, Home Assistant integration

---

## Strategy: Home Assistant as Integration Hub

Home Assistant is the recommended integration path. It already runs the Omada integration, exposing devices, clients, and controller state as entities. Instead of parsing manual CSV exports, we'll query HA's API.

**Why HA?**

- Already installed with Omada integration
- REST + WebSocket APIs work from any language (TypeScript, Rust)
- Add-ons are Docker containers — any language works
- Custom dashboard cards are JS/TS
- Only custom integrations require Python (and we can minimize that)

See [`home-assistant/integration-paths.md`](home-assistant/integration-paths.md) for full documentation.

---

## Next automation experiments (stay within repo rules)

All experiments should:

- **Avoid secrets in git** (use environment variables or a secrets manager).
- Produce **reproducible, shareable outputs** (`data/derived/`).
- Be **documented with a change note** when they alter live configuration.

### Omada

- [ ] Create a Node.js script that calls the Omada controller's export endpoint (if one exists) to automate CSV generation.
- [ ] Poll the Home Assistant REST API for Omada entities and dump state into `data/raw/` periodically.
- [ ] Explore the community Omada API wrapper (`ghaberek/omada-api`) for a small read-only proof-of-concept (e.g., "list adopted devices").

### Synology

- [ ] Set up DSM Task Scheduler to run a script that writes system health JSON to a shared folder; add a Git hook or cron to pull it into `data/raw/`.
- [ ] Poll the Home Assistant REST API for Synology DSM entities and dump state into `data/raw/`.
- [ ] Create a minimal Node.js script that authenticates to the DSM WebAPI and fetches storage/volume stats.

### Home Assistant (cross-cutting)

- [ ] Configure HA webhooks or the `rest_command` integration to push state snapshots to a local endpoint that writes files into `data/raw/`.
- [ ] Set up an HA automation that creates a timestamped export whenever a device goes offline (for investigations).

# Home Assistant Add-on Research Index

> Last updated: 2026-01-06

This directory contains intermediate research artifacts for Home Assistant add-on development.

## Research Files

| File                                                     | Description                                                   |
| -------------------------------------------------------- | ------------------------------------------------------------- |
| [addon-repo-structure.md](addon-repo-structure.md)       | Add-on repository layout, config files, installation process  |
| [container-architecture.md](container-architecture.md)   | Dockerfile patterns, S6-overlay, Supervisor API communication |
| [hacs-vs-addons.md](hacs-vs-addons.md)                   | Key differences between HACS and add-on repos                 |
| [non-python-examples.md](non-python-examples.md)         | Node-RED add-on analysis (JavaScript/Node.js patterns)        |
| [python-wasm-integration.md](python-wasm-integration.md) | WASM options in Python HA integrations                        |

## Key Findings Summary

1. **Add-ons are Docker containers** — Any language works (TypeScript ✓, Rust ✓, Go ✓)
2. **HACS ≠ Add-ons** — HACS is for integrations/cards (Python), add-ons are separate
3. **Supervisor API proxy** — Add-ons access HA via `http://supervisor/core/api/`
4. **Node-RED proves Node.js works** — Production-ready JavaScript add-on exists
5. **S6-overlay optional** — Only needed for multi-service orchestration

## Repository Structure for This Project

```
casa-katz-network-lab/           # This repo (scripts, docs)
│
├── addon/                        # Add-on subfolder
│   ├── repository.yaml           # Repo metadata
│   └── network-lab-reporter/     # The add-on
│       ├── config.yaml
│       ├── Dockerfile
│       ├── package.json
│       └── src/
│
└── packages/                     # Existing TypeScript code
    ├── network/
    └── ha-client/
```

See [../report.md](../report.md) for the full executive summary and recommendations.

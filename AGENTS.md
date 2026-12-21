# AGENTS.md — Network Lab Tooling

## Purpose

This **public** repository contains reusable tooling and add-ons for managing and inspecting TP-Link Omada + Home Assistant networks:

- Typed Omada OpenAPI Rust codegen (`crates/omada-openapi-gen`, `crates/omada-openapi`)
- CLI for Omada + Home Assistant inspection and safe dry-run-by-default mutations (`crates/ha-client`)
- Home Assistant Supervisor add-on (`network-lab-reporter/`)
- 1Password `.env` bootstrap (`scripts/bootstrap-env.sh`)

## Public vs. Private Data Boundary (`NETWORK_LAB_DATA_DIR`)

This repository is **public**. Keep household-specific network state out of git here:

- **Decoupled private data repo:** Set `NETWORK_LAB_DATA_DIR` in your local `.env` (gitignored) to point to a separate private repository holding:
  - Your real `.env.tpl` (with household controller IP, site name, and 1Password `op://` references)
  - Household investigations (`docs/omada/investigations/`)
  - Per-change notes, rollback commands, and redacted controller JSON snapshots (`docs/omada/changes/`)
  - Stabilization / hygiene plans (`docs/omada/`)
- **Bootstrap:** `NETWORK_LAB_DATA_DIR=/path/to/private-data-repo ./scripts/bootstrap-env.sh` automatically reads `$NETWORK_LAB_DATA_DIR/.env.tpl` and materializes gitignored `.env` (`chmod 600`) in one 1Password prompt.
- **Never commit** sensitive controller exports (`.cfg`, backups, VPN keys, SSID passphrases), raw household JSON snapshots, or personal/family device names into this public repository.
- **Safe writes:** All mutating `ha-client omada set-*` and `delete-*` subcommands are dry-run by default and require `--apply`. Record before/after rollback notes in `$NETWORK_LAB_DATA_DIR/docs/omada/changes/` for every live change.

## Style & Verification

- Keep CLI subcommands composable with both human-readable markdown and JSON outputs.
- Run `cargo test --workspace` after changing Rust crates.

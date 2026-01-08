# Home Assistant Add-on Research Report

> Executive Summary — 2026-01-06
> Updated: 2026-01-06 (Rust selected as implementation language)

## Goal

Build local automation to answer questions like "what Omada hardware do I have" by integrating with Home Assistant at `home.katz.zone`.

## Recommendation

**Build a Rust add-on**, not a Python integration.

### Why Rust

| Factor                | Rust Advantage                                                            |
| --------------------- | ------------------------------------------------------------------------- |
| **Container size**    | Static binary + Alpine or `scratch` base → 10-20MB vs 100MB+ with Node.js |
| **Memory footprint**  | No runtime, no GC overhead — critical for HA on RPi/NUC                   |
| **Robustness**        | `Result<T, E>` everywhere forces explicit error handling                  |
| **Type feedback**     | Compiler catches issues before runtime                                    |
| **HTTP/JSON**         | `reqwest` + `serde` are mature, async-native, and ergonomic               |
| **Cross-compilation** | `cross` or `cargo-zigbuild` handles arm64/armv7 cleanly                   |

### Approach Comparison

| Approach             | Pros                                          | Cons                                          |
| -------------------- | --------------------------------------------- | --------------------------------------------- |
| **Add-on (Rust)**    | Minimal footprint, type safety, single binary | Longer compile times, cross-compilation setup |
| Add-on (TypeScript)  | Fast iteration, JS ecosystem                  | Larger container, runtime overhead            |
| Integration (Python) | Native entities, config flows                 | Must be Python, complex async patterns        |

An add-on can:

- Run a single static binary with minimal dependencies
- Access HA API via `http://supervisor/core/api/`
- Provide a web UI via ingress (using `axum` or similar)
- Store data persistently in `/data`

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ Home Assistant Supervisor                                    │
│                                                             │
│  ┌─────────────────────┐     ┌─────────────────────────┐   │
│  │ Omada Integration   │     │ Network Lab Reporter    │   │
│  │ (TP-Link provided)  │     │ (Our Add-on)            │   │
│  │                     │     │                         │   │
│  │ device_tracker.*    │────▶│ - Query entities        │   │
│  │ switch.*            │     │ - Generate reports      │   │
│  │ sensor.*            │     │ - Store in /share       │   │
│  └─────────────────────┘     └─────────────────────────┘   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Implementation Plan

### Phase 1: Local HA Client (This Week)

Create `crates/ha-client/` to query HA from development machine:

```rust
// crates/ha-client/src/lib.rs
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};

pub struct HomeAssistantClient {
    url: String,
    token: String,
    client: reqwest::Client,
}

impl HomeAssistantClient {
    pub fn new(url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            token: token.into(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_states(&self) -> Result<Vec<EntityState>, Error> {
        self.client
            .get(format!("{}/api/states", self.url))
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?
            .json()
            .await
    }

    pub async fn get_omada_devices(&self) -> Result<Vec<EntityState>, Error> {
        let states = self.get_states().await?;
        Ok(states
            .into_iter()
            .filter(|s| s.entity_id.starts_with("device_tracker."))
            .collect())
    }
}
```

Test with:

```bash
HA_URL=https://home.katz.zone HA_TOKEN=xxx cargo run -p ha-client -- devices
```

### Phase 2: Add-on Prototype (Next Week)

Create minimal add-on structure:

```
addon/
├── repository.yaml
└── network-lab-reporter/
    ├── config.yaml
    ├── Dockerfile
    └── Cargo.toml
```

Dockerfile for Rust:

```dockerfile
FROM rust:1.83-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release

FROM alpine:3.21
COPY --from=builder /app/target/release/network-lab-reporter /usr/local/bin/
CMD ["/usr/local/bin/network-lab-reporter"]
```

### Phase 3: Integration (If Needed)

Only if we need custom entities not provided by Omada integration. Use the "add-on + thin integration" pattern:

- Add-on: All business logic (Rust)
- Integration: 100-line Python wrapper for entity registration

## Key Research Findings

### 1. Add-ons Support Any Language

Add-ons are Docker containers. Grafana (Go), InfluxDB (Go), and Mosquitto (C) prove compiled languages work at scale. Rust is a natural fit.

📄 [non-python-examples.md](intermediate/non-python-examples.md)

### 2. HACS and Add-ons Are Completely Separate

HACS manages Python integrations and JS cards. Add-ons are managed by Supervisor and installed via repository URLs. They don't overlap.

📄 [hacs-vs-addons.md](intermediate/hacs-vs-addons.md)

### 3. Supervisor Provides HA API Proxy

From inside an add-on:

```rust
let token = std::env::var("SUPERVISOR_TOKEN")?;
let response = client
    .get("http://supervisor/core/api/states")
    .header("Authorization", format!("Bearer {}", token))
    .send()
    .await?;
```

📄 [container-architecture.md](intermediate/container-architecture.md)

### 4. Python WASM Not Worth the Complexity

While possible, wrapping Rust in WASM for Python integrations adds complexity without much benefit. The "add-on + thin integration" pattern is better.

📄 [python-wasm-integration.md](intermediate/python-wasm-integration.md)

## Immediate Next Steps

1. **Create `.env`** with your HA long-lived access token:

   ```bash
   cp .env.example .env
   # Edit .env with token from HA → Profile → Long-Lived Access Tokens
   ```

2. **Create `crates/ha-client/`** with Rust client (see RFC-0001)

3. **Query Omada devices** to answer "what hardware do I have":
   ```bash
   cargo run -p ha-client -- devices --format table
   ```

## References

- [Add-on Repository Structure](intermediate/addon-repo-structure.md)
- [Container Architecture](intermediate/container-architecture.md)
- [HACS vs Add-ons](intermediate/hacs-vs-addons.md)
- [Non-Python Examples](intermediate/non-python-examples.md)
- [Python WASM Integration](intermediate/python-wasm-integration.md)
- [HA Developer Docs: Add-ons](https://developers.home-assistant.io/docs/add-ons)
- [Node-RED Add-on Source](https://github.com/hassio-addons/addon-node-red)

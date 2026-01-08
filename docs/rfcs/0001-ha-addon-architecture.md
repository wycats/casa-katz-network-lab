# RFC 0001: Home Assistant Add-on Architecture

- **Feature Name:** `ha-addon-architecture`
- **Start Date:** 2026-01-06
- **RFC PR:** (leave empty)
- **Status:** Draft

## Summary

Build a Rust-based Home Assistant add-on to query Omada network devices and generate reports. The add-on will communicate with Home Assistant via the Supervisor API proxy.

## Motivation

We want to answer questions like "what Omada hardware do I have?" by programmatically querying Home Assistant. The existing Omada integration exposes device data as HA entities, but there's no convenient way to aggregate and report on this data.

### Why an Add-on?

- **Docker isolation**: Runs alongside HA, not inside it
- **Language freedom**: Any language works (we choose Rust)
- **Supervisor API**: Simple HTTP access to HA data via `http://supervisor/core/api/`
- **Persistence**: Data survives add-on updates in `/data`

### Why Rust?

- **Minimal footprint**: Static binary, 10-20MB container vs 100MB+ with Node.js
- **Memory efficiency**: No runtime, no GC — important for Raspberry Pi deployments
- **Type safety**: `Result<T, E>` forces explicit error handling
- **Ecosystem**: `reqwest`, `serde`, `tokio` are mature and async-native

## Guide-level Explanation

### User Experience

1. User adds our repository to their HA Supervisor
2. User installs "Network Lab Reporter" add-on
3. Add-on appears in sidebar (via ingress)
4. User can:
   - View all Omada devices in a table
   - Generate reports (Markdown/JSON)
   - Schedule periodic exports

### Developer Experience

```bash
# Local development (queries HA directly)
cp .env.example .env
# Edit .env with HA_URL and HA_TOKEN

cargo run -p ha-client -- devices
cargo run -p ha-client -- report --format markdown

# Build add-on container
cd addon/network-lab-reporter
docker build -t network-lab-reporter .
```

## Reference-level Explanation

### Repository Structure

```
casa-katz-network-lab/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── ha-client/                # HA API client library
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            # Client implementation
│   │       ├── entities.rs       # Entity types
│   │       └── error.rs          # Error types
│   └── ha-cli/                   # CLI binary (optional)
│       ├── Cargo.toml
│       └── src/main.rs
├── addon/
│   ├── repository.yaml           # Supervisor repo metadata
│   └── network-lab-reporter/
│       ├── config.yaml           # Add-on configuration
│       ├── Dockerfile
│       └── Cargo.toml            # Add-on binary
└── packages/                     # Existing TypeScript (scripts)
```

### Crate: `ha-client`

Core library for HA API interaction.

```rust
// crates/ha-client/src/lib.rs

use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct HomeAssistantClient {
    base_url: String,
    token: String,
    client: Client,
}

#[derive(Debug, Deserialize)]
pub struct EntityState {
    pub entity_id: String,
    pub state: String,
    pub attributes: serde_json::Value,
    pub last_changed: String,
    pub last_updated: String,
}

impl HomeAssistantClient {
    /// Create client for external access (development)
    pub fn new(url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            base_url: url.into(),
            token: token.into(),
            client: Client::new(),
        }
    }

    /// Create client for Supervisor access (inside add-on)
    pub fn from_supervisor() -> Result<Self, Error> {
        let token = std::env::var("SUPERVISOR_TOKEN")
            .map_err(|_| Error::MissingSupervisorToken)?;
        Ok(Self {
            base_url: "http://supervisor/core/api".into(),
            token,
            client: Client::new(),
        })
    }

    pub async fn get_states(&self) -> Result<Vec<EntityState>, Error> {
        let response = self.client
            .get(format!("{}/states", self.base_url))
            .bearer_auth(&self.token)
            .send()
            .await?
            .error_for_status()?;

        Ok(response.json().await?)
    }

    pub async fn get_entities_by_domain(&self, domain: &str) -> Result<Vec<EntityState>, Error> {
        let states = self.get_states().await?;
        let prefix = format!("{}.", domain);
        Ok(states.into_iter().filter(|s| s.entity_id.starts_with(&prefix)).collect())
    }
}
```

### Dependencies

```toml
# crates/ha-client/Cargo.toml
[package]
name = "ha-client"
version = "0.1.0"
edition = "2024"

[dependencies]
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

### Add-on Configuration

```yaml
# addon/network-lab-reporter/config.yaml
name: Network Lab Reporter
version: "0.1.0"
slug: network-lab-reporter
description: Query Omada devices and generate network reports
url: https://github.com/wycats/casa-katz-network-lab
arch:
  - amd64
  - aarch64
homeassistant_api: true
ingress: true
ingress_port: 8099
panel_icon: mdi:network
startup: application
boot: auto
options:
  report_format: markdown
schema:
  report_format: str
```

### Dockerfile

```dockerfile
# addon/network-lab-reporter/Dockerfile
ARG BUILD_ARCH=amd64

# Build stage
FROM rust:1.83-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY addon/network-lab-reporter/ ./addon/network-lab-reporter/
RUN cargo build --release --package network-lab-reporter

# Runtime stage
FROM alpine:3.21
COPY --from=builder /build/target/release/network-lab-reporter /usr/local/bin/
COPY addon/network-lab-reporter/run.sh /

# Labels required by Supervisor
ARG BUILD_ARCH
ARG BUILD_VERSION
LABEL \
    io.hass.name="Network Lab Reporter" \
    io.hass.version="${BUILD_VERSION}" \
    io.hass.type="addon" \
    io.hass.arch="${BUILD_ARCH}"

CMD ["/run.sh"]
```

### Supervisor API Communication

Inside the add-on, the `SUPERVISOR_TOKEN` environment variable is automatically set:

```rust
let client = HomeAssistantClient::from_supervisor()?;
let devices = client.get_entities_by_domain("device_tracker").await?;
```

The Supervisor proxies requests to `http://supervisor/core/api/*` with authentication.

## Drawbacks

- **Build complexity**: Cross-compilation for arm64/armv7 requires `cross` or multi-stage Docker builds
- **Iteration speed**: Rust compile times slower than interpreted languages
- **No custom entities**: Add-ons can't directly create HA entities (would need Python integration wrapper)

## Rationale and Alternatives

### Alternative: TypeScript Add-on

Pros:

- Faster iteration
- Existing codebase in TypeScript

Cons:

- Larger container (~100MB vs ~15MB)
- Runtime memory overhead
- Less robust error handling

### Alternative: Python Integration

Pros:

- Native HA entities
- Config flow UI

Cons:

- Must be Python
- Complex async patterns
- Runs inside HA Core (stability risk)

## Prior Art

- **Grafana add-on** (Go): Compiled binary, minimal container
- **InfluxDB add-on** (Go): Similar pattern
- **Mosquitto add-on** (C): Proves compiled languages work

## Unresolved Questions

1. **WebSocket support**: Should we use HA's WebSocket API for real-time updates?
2. **Ingress UI**: What web framework for the dashboard? (`axum` + HTMX? Leptos?)
3. **Report scheduling**: Cron-style or event-driven?

## Future Possibilities

- **Dashboard card**: HACS-distributed Lovelace card for visualization
- **Thin Python integration**: If we need custom entities, add a ~100-line Python wrapper
- **Omada direct access**: Query Omada controller directly (bypass HA) for more data

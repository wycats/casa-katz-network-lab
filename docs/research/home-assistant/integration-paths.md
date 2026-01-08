# Home Assistant Integration Paths

> Researched: 2026-01-06

## TL;DR

Home Assistant offers several extension points. Given a preference for **TypeScript and Rust** over Python, the best paths are:

| Path                          | Language     | Effort | Best For                                           |
| ----------------------------- | ------------ | ------ | -------------------------------------------------- |
| **REST/WebSocket API Client** | TS/Rust      | Low    | External tools, dashboards, automation scripts     |
| **Add-ons**                   | Any (Docker) | Medium | Long-running services, sidecars                    |
| **Custom Dashboard Cards**    | JS/TS        | Medium | Network visualization, custom UI                   |
| **Custom Integrations**       | Python only  | High   | New device types, entities (no escape from Python) |

**Recommended starting point**: Build a TypeScript WebSocket client that connects to HA, then evolve toward add-ons and custom cards.

---

## 1. REST API

Home Assistant exposes a REST API at `http://<ha-ip>:8123/api/`.

### Authentication

Generate a **Long-Lived Access Token** in HA:

1. Go to Profile → Security → Long-Lived Access Tokens
2. Create token, copy immediately

### Endpoints

| Endpoint                           | Method | Description         |
| ---------------------------------- | ------ | ------------------- |
| `/api/`                            | GET    | API status check    |
| `/api/config`                      | GET    | HA configuration    |
| `/api/states`                      | GET    | All entity states   |
| `/api/states/<entity_id>`          | GET    | Single entity state |
| `/api/states/<entity_id>`          | POST   | Update entity state |
| `/api/services/<domain>/<service>` | POST   | Call a service      |
| `/api/events/<event_type>`         | POST   | Fire an event       |
| `/api/history/period/<timestamp>`  | GET    | Historical states   |
| `/api/template`                    | POST   | Render a template   |

### Example (TypeScript)

```typescript
const HA_URL = "http://homeassistant.local:8123";
const TOKEN = process.env.HA_TOKEN;

async function getStates() {
  const response = await fetch(`${HA_URL}/api/states`, {
    headers: {
      Authorization: `Bearer ${TOKEN}`,
      "Content-Type": "application/json",
    },
  });
  return response.json();
}
```

---

## 2. WebSocket API

More powerful than REST—supports **real-time subscriptions** to state changes, events, and triggers.

### Connection Flow

1. Connect to `ws://<ha-ip>:8123/api/websocket`
2. Receive `auth_required` message
3. Send `{ "type": "auth", "access_token": "TOKEN" }`
4. Receive `auth_ok`
5. Send commands with incrementing `id` field

### Key Commands

```typescript
// Get all states
{ "id": 1, "type": "get_states" }

// Subscribe to state changes
{ "id": 2, "type": "subscribe_events", "event_type": "state_changed" }

// Subscribe to specific trigger
{ "id": 3, "type": "subscribe_trigger", "trigger": {
    "platform": "state",
    "entity_id": "binary_sensor.motion",
    "to": "on"
  }
}

// Call a service
{ "id": 4, "type": "call_service", "domain": "light", "service": "turn_on",
  "target": { "entity_id": "light.living_room" }
}

// Ping/pong heartbeat
{ "id": 5, "type": "ping" }
```

### Official JS Library

HA maintains a JS WebSocket library: [home-assistant-js-websocket](https://github.com/home-assistant/home-assistant-js-websocket)

```typescript
import {
  createConnection,
  subscribeEntities,
} from "home-assistant-js-websocket";

const connection = await createConnection({ auth });
subscribeEntities(connection, (entities) => {
  console.log("Entities updated:", entities);
});
```

---

## 3. Add-ons (Docker Containers)

Add-ons are Docker containers that run alongside HA. **Any language works** because you're just building a container.

### Structure

```
addon_name/
  config.yaml       # Add-on metadata
  Dockerfile        # Container definition
  run.sh            # Entry point (or any binary)
  translations/
    en.yaml
```

### config.yaml Example

```yaml
name: "Network Lab Reporter"
version: "1.0.0"
slug: network-lab-reporter
description: "Generates network reports from Omada data"
arch:
  - amd64
  - aarch64
homeassistant_api: true # Access HA API via http://supervisor/core/api
map:
  - type: share
    read_only: false
```

### Rust/TypeScript Add-on

```dockerfile
# Dockerfile for a Rust add-on
ARG BUILD_FROM
FROM $BUILD_FROM

# Install Rust binary
COPY target/release/network-reporter /usr/local/bin/

CMD ["/usr/local/bin/network-reporter"]
```

For TypeScript:

```dockerfile
ARG BUILD_FROM
FROM $BUILD_FROM

RUN apk add --no-cache nodejs npm
COPY package.json pnpm-lock.yaml ./
RUN npm install -g pnpm && pnpm install --frozen-lockfile
COPY . .

CMD ["node", "dist/index.js"]
```

### HA Supervisor API

Add-ons can access HA internals via `http://supervisor`:

- `http://supervisor/core/api/...` — HA REST API
- `http://supervisor/addons` — Add-on management
- Auth: Use `$SUPERVISOR_TOKEN` environment variable

---

## 4. Custom Dashboard Cards

Custom cards are **JavaScript/TypeScript** web components that render in HA dashboards.

### Basic Card

```javascript
class NetworkStatusCard extends HTMLElement {
  set hass(hass) {
    const omadaEntity = hass.states["sensor.omada_controller"];
    this.innerHTML = `
      <ha-card header="Network Status">
        <div class="card-content">
          Controller: ${omadaEntity?.state ?? "unavailable"}
        </div>
      </ha-card>
    `;
  }

  setConfig(config) {
    this.config = config;
  }

  getCardSize() {
    return 2;
  }
}

customElements.define("network-status-card", NetworkStatusCard);
```

### Using LitElement (Recommended)

```typescript
import { LitElement, html, css } from "lit";
import { customElement, property } from "lit/decorators.js";

@customElement("network-topology-card")
class NetworkTopologyCard extends LitElement {
  @property() hass: any;
  @property() config: any;

  render() {
    return html`
      <ha-card header="Network Topology">
        <div class="card-content">
          <!-- Render topology visualization -->
        </div>
      </ha-card>
    `;
  }

  setConfig(config: any) {
    this.config = config;
  }

  static styles = css`
    .card-content {
      padding: 16px;
    }
  `;
}
```

### WASM Integration

Custom cards can load WASM modules for compute-heavy operations:

```typescript
import init, { calculate_topology } from "./pkg/network_viz.js";

class WasmNetworkCard extends HTMLElement {
  async connectedCallback() {
    await init();
    const topology = calculate_topology(this.deviceData);
    this.renderTopology(topology);
  }
}
```

---

## 5. Custom Integrations (Python Only)

Unfortunately, **custom integrations must be Python**. They define:

- Platforms (sensor, switch, binary_sensor, etc.)
- Config flows
- Entity types

If you need new entity types or deep HA integration, there's no escape from Python. However, a Python integration can call out to a Rust/TS service.

### Hybrid Pattern

```
┌─────────────────┐     ┌──────────────────┐
│ HA Integration  │────▶│ TypeScript/Rust  │
│ (Python wrapper)│     │ Service (Add-on) │
└─────────────────┘     └──────────────────┘
```

The Python integration becomes a thin wrapper that calls your TS/Rust add-on via HTTP.

---

## Omada Integration Entities

The existing Omada HA integration (which you have installed) exposes:

| Entity Type      | Examples                               |
| ---------------- | -------------------------------------- |
| `device_tracker` | Each client connected to network       |
| `binary_sensor`  | Controller connectivity, device status |
| `sensor`         | Client counts, bandwidth, uptime       |
| `switch`         | PoE port control, SSID enable/disable  |
| `update`         | Firmware update availability           |
| `button`         | Reboot devices                         |

These entities are already available via the API. Your scripts can query them instead of parsing CSV exports.

---

## Recommended Evolution Path

### Phase 1: API Client (Current Repo)

- Create `packages/ha-client/` with TypeScript WebSocket client
- Query Omada entities from HA instead of parsing exports
- Subscribe to state changes for real-time monitoring

### Phase 2: Add-on

- Package the report generator as an HA add-on
- Run on a schedule, store reports in `/share/network-lab/`
- Expose a simple web UI via ingress

### Phase 3: Custom Cards

- Build a network topology card
- Show device health, bandwidth, and alerts
- Use the add-on as a data source

### Phase 4: (If Needed) Thin Python Integration

- If you need custom entities not in the Omada integration
- Python wrapper that calls your add-on

---

## Resources

- [HA REST API Docs](https://developers.home-assistant.io/docs/api/rest)
- [HA WebSocket API Docs](https://developers.home-assistant.io/docs/api/websocket)
- [Add-on Development](https://developers.home-assistant.io/docs/add-ons)
- [Custom Cards](https://developers.home-assistant.io/docs/frontend/custom-ui/custom-card)
- [home-assistant-js-websocket](https://github.com/home-assistant/home-assistant-js-websocket)
- [Example Add-on Repository](https://github.com/home-assistant/addons-example)

# Non-Python Add-on Examples

> Researched: 2026-01-06

## Node-RED Add-on (JavaScript/Node.js)

The [Node-RED add-on](https://github.com/hassio-addons/addon-node-red) is a production-ready example of a JavaScript-based HA add-on.

### Key Architecture Patterns

#### Dockerfile

```dockerfile
ARG BUILD_FROM=ghcr.io/hassio-addons/base:19.0.0
FROM ${BUILD_FROM}

# Install Node.js
RUN apk add --no-cache \
    nodejs=22.16.0-r2 \
    npm=11.6.4-r0

# Install app
WORKDIR /opt
COPY package.json /opt/
RUN npm install --no-audit --no-fund --omit=dev

# Copy app files
COPY rootfs /

# Labels
LABEL \
    io.hass.name="Node-RED" \
    io.hass.type="addon" \
    io.hass.arch="${BUILD_ARCH}"
```

#### Config Reading (JavaScript)

```javascript
const fs = require("fs");
const options = JSON.parse(fs.readFileSync("/data/options.json", "utf8"));

// Use options
if (options.theme !== "default") {
  config.editorTheme.theme = options.theme;
}
```

#### S6 Service Definition

The add-on uses S6-overlay for service management, but this is **optional** for simpler add-ons.

### Supervisor API Access

The add-on accesses HA via the internal proxy:

```javascript
// Using the supervisor proxy (no auth needed for internal calls)
const response = await fetch("http://supervisor/core/api/states");
```

With authentication when required:

```javascript
const response = await fetch("http://supervisor/core/api/config", {
  headers: {
    Authorization: `Bearer ${process.env.SUPERVISOR_TOKEN}`,
  },
});
```

## Other Non-Python Add-ons

| Add-on                                                                      | Language            | Notes                               |
| --------------------------------------------------------------------------- | ------------------- | ----------------------------------- |
| [VS Code](https://github.com/hassio-addons/addon-vscode)                    | Multi (code-server) | Runs code-server (Node.js/Electron) |
| [Mosquitto](https://github.com/home-assistant/addons/tree/master/mosquitto) | C                   | MQTT broker                         |
| [MariaDB](https://github.com/home-assistant/addons/tree/master/mariadb)     | C/C++               | Database                            |
| [Grafana](https://github.com/hassio-addons/addon-grafana)                   | Go                  | Monitoring                          |
| [InfluxDB](https://github.com/hassio-addons/addon-influxdb)                 | Go                  | Time-series DB                      |

## Patterns for TypeScript Add-ons

Based on Node-RED and similar add-ons, a TypeScript add-on would look like:

### Dockerfile

```dockerfile
ARG BUILD_FROM=ghcr.io/home-assistant/amd64-base:latest
FROM ${BUILD_FROM}

# Node.js 22 LTS
RUN apk add --no-cache nodejs npm

WORKDIR /app

# Install dependencies
COPY package.json pnpm-lock.yaml ./
RUN npm install -g pnpm && pnpm install --frozen-lockfile --prod

# Copy compiled TypeScript
COPY dist/ ./dist/

# Entry script
COPY run.sh /
RUN chmod a+x /run.sh

CMD ["/run.sh"]
```

### run.sh

```bash
#!/usr/bin/with-contenv bashio

bashio::log.info "Starting Network Lab Reporter..."

# Node.js can run TypeScript directly with Node 22+
exec node /app/dist/index.js
```

Or with native TypeScript execution (Node 22+):

```bash
#!/usr/bin/with-contenv bashio
exec node --experimental-strip-types /app/src/index.ts
```

### Reading Config

```typescript
import { readFileSync } from "node:fs";

interface AddonOptions {
  report_interval: number;
  debug: boolean;
}

const options: AddonOptions = JSON.parse(
  readFileSync("/data/options.json", "utf8")
);
```

### Accessing HA API

```typescript
const SUPERVISOR_TOKEN = process.env.SUPERVISOR_TOKEN;

async function getOmadaEntities() {
  const response = await fetch("http://supervisor/core/api/states", {
    headers: {
      Authorization: `Bearer ${SUPERVISOR_TOKEN}`,
      "Content-Type": "application/json",
    },
  });

  const states = await response.json();
  return states.filter((s: any) => s.entity_id.startsWith("device_tracker."));
}
```

## Key Takeaways

1. **Node.js/TypeScript is fully supported** — Node-RED proves this at scale
2. **S6-overlay is optional** — Simple single-process apps don't need it
3. **Use the community base image** (`ghcr.io/hassio-addons/base`) for extras like bashio
4. **Config is always JSON** at `/data/options.json`
5. **Internal API proxy** makes auth simple via `$SUPERVISOR_TOKEN`

## References

- [Node-RED Add-on Source](https://github.com/hassio-addons/addon-node-red)
- [Community Add-ons Org](https://github.com/hassio-addons)
- [Official Add-ons](https://github.com/home-assistant/addons)

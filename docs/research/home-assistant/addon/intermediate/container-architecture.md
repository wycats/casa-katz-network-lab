# Container Architecture

> Researched: 2026-01-06

## Base Images

Home Assistant provides base images for add-on development:

| Image                                | Use Case                              |
| ------------------------------------ | ------------------------------------- |
| `ghcr.io/home-assistant/{arch}-base` | Minimal Alpine Linux                  |
| `ghcr.io/hassio-addons/base`         | Community base with S6, bashio, nginx |

The `{arch}` placeholder is replaced during build: `amd64`, `aarch64`, `armv7`, `armhf`, `i386`.

## Dockerfile Pattern

```dockerfile
ARG BUILD_FROM=ghcr.io/home-assistant/amd64-base:latest
FROM ${BUILD_FROM}

# Install Node.js (Alpine)
RUN apk add --no-cache nodejs npm

# Copy and install app
WORKDIR /app
COPY package.json pnpm-lock.yaml ./
RUN npm install -g pnpm && pnpm install --frozen-lockfile --prod
COPY dist/ ./dist/

# Entry point
COPY run.sh /
RUN chmod a+x /run.sh
CMD ["/run.sh"]

# Labels (required)
ARG BUILD_ARCH
ARG BUILD_VERSION
LABEL \
    io.hass.version="${BUILD_VERSION}" \
    io.hass.type="addon" \
    io.hass.arch="${BUILD_ARCH}"
```

## Supervisor API Communication

Add-ons communicate with Home Assistant via internal DNS:

| URL                              | Purpose           | Auth                |
| -------------------------------- | ----------------- | ------------------- |
| `http://supervisor/core/api/`    | HA REST API proxy | `$SUPERVISOR_TOKEN` |
| `ws://supervisor/core/websocket` | HA WebSocket API  | `$SUPERVISOR_TOKEN` |
| `http://supervisor/`             | Supervisor API    | `$SUPERVISOR_TOKEN` |

### Example: Query HA States

```bash
curl -X GET \
  -H "Authorization: Bearer ${SUPERVISOR_TOKEN}" \
  -H "Content-Type: application/json" \
  http://supervisor/core/api/states
```

### In TypeScript

```typescript
const states = await fetch("http://supervisor/core/api/states", {
  headers: {
    Authorization: `Bearer ${process.env.SUPERVISOR_TOKEN}`,
    "Content-Type": "application/json",
  },
}).then((r) => r.json());
```

## S6-Overlay

S6 is an init system for running multiple services in a container. **Optional** for simple add-ons.

### When You Need S6

- Multiple long-running processes (e.g., nginx + app)
- Service dependency management
- Log aggregation

### When You Don't Need S6

- Single-process apps
- Simple TypeScript/Node.js services
- No complex orchestration

### Using S6

Set in `config.yaml`:

```yaml
init: false # Disable Docker's init, use S6
```

Service definition in `/etc/services.d/myservice/run`:

```bash
#!/usr/bin/with-contenv bashio
exec node /app/dist/index.js
```

## Configuration Access

User configuration from the add-on settings UI is available at:

```
/data/options.json
```

Example:

```json
{
  "report_interval": 3600,
  "debug": false
}
```

Read in TypeScript:

```typescript
import { readFileSync } from "fs";
const options = JSON.parse(readFileSync("/data/options.json", "utf8"));
```

Or with bashio:

```bash
CONFIG_PATH=/data/options.json
INTERVAL=$(bashio::config 'report_interval')
```

## Persistent Storage

| Path      | Purpose                                      |
| --------- | -------------------------------------------- |
| `/data`   | Add-on persistent storage (survives updates) |
| `/config` | HA config directory (if mapped)              |
| `/share`  | Shared storage across add-ons                |
| `/ssl`    | SSL certificates                             |

## References

- [Add-on configuration](https://developers.home-assistant.io/docs/add-ons/configuration)
- [Add-on communication](https://developers.home-assistant.io/docs/add-ons/communication)
- [S6-overlay docs](https://github.com/just-containers/s6-overlay)

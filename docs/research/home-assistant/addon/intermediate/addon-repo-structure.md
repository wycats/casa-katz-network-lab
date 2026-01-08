# Add-on Repository Structure

> Researched: 2026-01-06

## Overview

An add-on repository is a GitHub repo containing one or more add-ons. Users install by adding the repo URL to their Supervisor.

## Required Files

### `repository.yaml` (at repo root)

```yaml
name: Casa Katz Network Lab
url: https://github.com/wycats/casa-katz-network-lab
maintainer: Yehuda Katz <wycats@gmail.com>
```

| Key          | Required | Description                   |
| ------------ | -------- | ----------------------------- |
| `name`       | Yes      | Display name in Supervisor UI |
| `url`        | No       | Homepage/docs URL             |
| `maintainer` | No       | Contact info                  |

### Add-on Folder Structure

Each add-on lives in its own folder:

```
my-addon-repo/
├── repository.yaml
├── addon-one/
│   ├── config.yaml      # Add-on metadata (required)
│   ├── Dockerfile       # Container build (required)
│   ├── DOCS.md          # User documentation
│   ├── CHANGELOG.md
│   ├── icon.png         # 256x256 PNG
│   ├── logo.png         # 256x256 PNG
│   └── translations/
│       └── en.yaml
└── addon-two/
    └── ...
```

## Installation Process

Users add repositories via:

1. **Supervisor UI**: Settings → Add-ons → Add-on Store → ⋮ → Repositories
2. **My Home Assistant link**: Generate at https://my.home-assistant.io/create-link/

Example My HA link:

```
https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https://github.com/wycats/casa-katz-network-lab
```

## config.yaml (Add-on Metadata)

```yaml
name: Network Lab Reporter
version: "1.0.0"
slug: network-lab-reporter
description: Network reports and Omada data analysis
arch:
  - amd64
  - aarch64
url: https://github.com/wycats/casa-katz-network-lab
homeassistant_api: true # Access HA API via http://supervisor/core/api
ingress: true # Embed UI in HA sidebar
ingress_port: 8099
panel_icon: mdi:network
startup: application
boot: auto
map:
  - type: share
    read_only: false
options:
  report_interval: 3600
schema:
  report_interval: int
```

### Key Options

| Option                    | Purpose                                     |
| ------------------------- | ------------------------------------------- |
| `homeassistant_api: true` | Enables `$SUPERVISOR_TOKEN` and API proxy   |
| `hassio_api: true`        | Access Supervisor API for add-on management |
| `ingress: true`           | Embed web UI in HA sidebar                  |
| `map`                     | Mount HA directories (share, ssl, config)   |

## References

- [Official docs](https://developers.home-assistant.io/docs/add-ons/repository)
- [Example repo](https://github.com/home-assistant/addons-example)

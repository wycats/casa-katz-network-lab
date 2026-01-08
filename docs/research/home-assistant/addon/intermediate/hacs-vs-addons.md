# HACS vs Add-on Repositories

> Researched: 2026-01-06

## TL;DR

| Aspect           | HACS                               | Add-on Repository           |
| ---------------- | ---------------------------------- | --------------------------- |
| **Purpose**      | Custom integrations, cards, themes | Docker containers           |
| **Language**     | Python (integrations), JS (cards)  | Any (it's Docker)           |
| **Installation** | HACS UI                            | Supervisor → Add-on Store   |
| **Runs as**      | Part of HA Core                    | Separate container          |
| **Distribution** | `hacs.json` + GitHub releases      | `repository.yaml` + folders |

## HACS (Home Assistant Community Store)

HACS manages:

1. **Custom Integrations** — Python code in `custom_components/`
2. **Dashboard Cards** — JavaScript/TypeScript Lovelace cards
3. **Themes** — CSS/YAML theme files
4. **Python Scripts** — Automation scripts
5. **AppDaemon Apps** — Python automation apps

### HACS Integration Structure

```
my-integration/
├── custom_components/
│   └── my_integration/
│       ├── __init__.py
│       ├── manifest.json
│       ├── config_flow.py
│       └── sensor.py
├── hacs.json
└── README.md
```

**Key limitation**: Custom integrations MUST be Python. There's no way around this for HA Core integrations.

### HACS Dashboard Card Structure

```
my-card/
├── dist/
│   └── my-card.js
├── hacs.json
└── README.md
```

Cards CAN be TypeScript (compiled to JS).

## Add-on Repositories

Add-ons are **Docker containers** managed by the Supervisor. They run alongside HA, not inside it.

### Add-on Structure

```
my-addon-repo/
├── repository.yaml
└── my-addon/
    ├── config.yaml
    ├── Dockerfile
    └── run.sh
```

**Key advantage**: Any language works — TypeScript, Rust, Go, whatever runs in Docker.

## From HACS FAQ

> "HACS does not handle add-ons. Add-ons and HACS have nothing to do with each other, they are completely different."

Source: https://hacs.xyz/docs/faq/addons/

## Can One Repo Serve Both?

**Not directly.** They use different mechanisms:

- HACS looks for `hacs.json` and `custom_components/` or `dist/`
- Supervisor looks for `repository.yaml` and add-on folders with `config.yaml`

### Monorepo Approach

You CAN have both in the same GitHub repo with different entry points:

```
casa-katz-network-lab/
├── repository.yaml              # For Supervisor (add-ons)
├── hacs.json                    # For HACS (cards only, not integrations)
├── addon/
│   └── network-reporter/
│       ├── config.yaml
│       └── Dockerfile
├── custom_components/           # If you need a Python integration
│   └── casa_katz/
│       └── __init__.py
└── dist/                        # Dashboard cards
    └── network-topology-card.js
```

But this gets complex. **Recommendation**: Start with just the add-on, add HACS card later if needed.

## What We Need for Casa Katz

| Component                 | Distribution       | Language          |
| ------------------------- | ------------------ | ----------------- |
| Data processing / reports | Add-on             | TypeScript ✓      |
| HA API client             | Add-on             | TypeScript ✓      |
| Dashboard cards           | HACS (Plugin)      | TypeScript → JS ✓ |
| Custom entities           | HACS (Integration) | Python 😞         |

**Strategy**: Build the add-on first (TypeScript). Only add a Python integration if we need custom entity types not provided by the existing Omada integration.

## References

- [HACS FAQ on Add-ons](https://hacs.xyz/docs/faq/addons/)
- [HACS Publishing Guide](https://hacs.xyz/docs/publish/start)
- [Add-on Repository Docs](https://developers.home-assistant.io/docs/add-ons/repository)

# Network Lab Reporter

A Home Assistant add-on that queries TP-Link Omada network devices and generates status reports.

## What it does

- Connects to your Omada Controller via the OpenAPI
- Queries device status (switches, APs, gateways)
- Retrieves client information and traffic statistics
- Collects active alerts
- Generates a consolidated report in Markdown or JSON format

## Configuration

| Option                | Type     | Required | Description                                                  |
| --------------------- | -------- | -------- | ------------------------------------------------------------ |
| `omada_url`           | URL      | Yes      | Your Omada Controller URL (e.g., `https://omada.local:8043`) |
| `omada_client_id`     | String   | Yes      | OpenAPI client ID from Omada Controller                      |
| `omada_client_secret` | Password | Yes      | OpenAPI client secret                                        |
| `report_format`       | Select   | No       | Output format: `markdown` (default) or `json`                |
| `output_directory`    | String   | No       | Where to save reports (default: `/share/network-reports`)    |

## Example Automation

Schedule daily network reports using Home Assistant automations:

```yaml
automation:
  - alias: "Daily Network Report"
    trigger:
      - platform: time
        at: "06:00:00"
    action:
      - service: hassio.addon_start
        data:
          addon: local_network-lab-reporter
```

## Output

Reports are saved with timestamped filenames:

- `2026-01-07-0600-report.md` (Markdown format)
- `2026-01-07-0600-report.json` (JSON format)

Access reports from the `/share/network-reports` directory, which is accessible from other add-ons and the Samba share.

# Integration Plan (Checklist)

## Phase 1 — Topology & link-speed sanity
- Verify ER7412↔switch uplink is 2.5G.
- Fix EAP670 uplink path (prefer wired back to core switch).
- Investigate “Config Result: Incompatible” and identify the specific feature causing it.

## Phase 2 — VLAN segmentation
Suggested VLANs:
- VLAN 10 TRUSTED
- VLAN 20 SERVERS (HA + Synology)
- VLAN 30 IOT
- VLAN 40 CAMERAS (future)
- VLAN 50 GUEST

Firewall intent:
- IOT → TRUSTED: block
- IOT → SERVERS: allow only HA + DNS/NTP
- CAMERAS → Internet: block
- CAMERAS → Synology: allow
- GUEST → TRUSTED/SERVERS: block
- TRUSTED → all: allow

## Phase 3 — SSIDs
- Trusted SSID: 5/6 GHz preferred
- IoT SSID: 2.4 GHz only, WPA2
- Guest SSID: isolation on

## Phase 4 — mDNS (if needed)
- Enable mDNS forwarding only for required services/VLAN pairs.

## Phase 5 — HA integration
- Omada integration for presence + alerts (requires controller access).
- Automations: new client notify, AP/switch offline notify, optional quarantine workflow.

## Phase 6 — Synology durability
- Back up HA to Synology share + snapshots.
- Optional: LACP (2×1G) or 10GbE upgrade.

## Phase 7 — Remote access
- VPN (WireGuard if preferred) on ER7412; avoid port forwards.

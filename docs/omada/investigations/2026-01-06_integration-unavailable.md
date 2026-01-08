# Investigation: Omada Integration Unavailable (2026-01-06)

## Summary

The Omada integration entities in Home Assistant are showing as `unavailable` after reconnecting the integration. This indicates the HA → Omada Controller connection may be working, but the controller cannot reach the devices.

## Observations

### Timeline

| Time             | Event                                                      |
| ---------------- | ---------------------------------------------------------- |
| 2026-01-05 23:53 | Last known working state (entities had `restored: true`)   |
| 2026-01-06 22:31 | HA restart, old entities restored from cache               |
| 2026-01-06 22:36 | Integration reconnected (entities show tplink_omada brand) |
| 2026-01-06 22:44 | Devices still showing unavailable                          |

### Entity Evidence

**Before reconnection** (restored entities):

```json
{
  "entity_id": "switch.poe_switch_port_1_poe",
  "state": "unavailable",
  "attributes": {
    "friendly_name": "Port 1 PoE",
    "restored": true, // <-- from cache
    "supported_features": 0
  }
}
```

**After reconnection** (live integration):

```json
{
  "entity_id": "update.gateway_firmware",
  "state": "unavailable",
  "attributes": {
    "device_class": "firmware",
    "entity_picture": "https://brands.home-assistant.io/_/tplink_omada/icon.png", // <-- integration connected
    "friendly_name": "Gateway Firmware",
    "supported_features": 21
  }
}
```

The presence of `entity_picture` (brand icon) without `restored: true` confirms the integration is connected, but devices are unreachable.

### Detected Devices

From `ha-client report`:

| Name                  | Type         | Status      | Entities |
| --------------------- | ------------ | ----------- | -------- |
| downstairs_hallway_ap | Access Point | Unavailable | 1        |
| yehuda_s_office_ap    | Access Point | Unavailable | 1        |
| gateway               | Gateway      | Unavailable | 20       |
| poe_switch            | Switch       | Unavailable | 52       |
| 10_27_f5_f3_ac_d2     | Unknown      | Unavailable | 1        |

## Possible Causes

1. **Omada Controller offline** — Controller VM/container not running
2. **Network partition** — Controller can't reach devices on management VLAN
3. **Device adoption lost** — Devices need re-adoption in controller
4. **Firewall rules** — HA or controller blocked from device communication
5. **Controller IP changed** — Integration configured with old IP

## Recommended Actions

- [ ] Verify Omada Controller web UI is accessible
- [ ] Check if devices show as "connected" in Omada Controller
- [ ] Verify management VLAN connectivity
- [ ] Review controller logs for errors
- [ ] Re-adopt any devices showing as "pending" in controller

## Resolution

_To be filled in when resolved_

## Related

- [Omada integration docs](https://www.home-assistant.io/integrations/tplink_omada/)
- [ha-client report command](../../../crates/ha-client/src/main.rs)

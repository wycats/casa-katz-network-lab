# Investigation — Switch disconnect alerts (2026-01-05)

## What we saw
Omada Site Alerts export shows two switch disconnect events:

- 2026-01-05 08:13:43 — switch **C0-06-C3-F2-57-AB** disconnected
- 2026-01-05 08:14:03 — switch **00-5F-67-75-DB-D5** disconnected

At the same time, `clientConnectionTrend` shows a small dip:
- 08:10: total clients 76 (wireless 70)
- 08:15: total clients 73 (wireless 68)

## Open questions
1) Which physical switches are these MAC addresses?
   - The current DeviceList export includes the SG3428XPP-M2 switch with MAC **98-03-8E-79-20-5C**, so these are *different* devices.
2) Are these legacy switches still adopted in the controller? Or were they briefly seen and then removed?
3) Was there a controller event (reboot/adopt/migrate) around 08:13–08:14?

## Next data to collect
- Omada **Devices list** screenshot around the time of the event (filter by disconnected).
- If available: a **Device Events** export (or a broader Site Alerts export range).
- If the MACs still appear in Omada, grab:
  - model / name
  - last seen
  - uplink and port

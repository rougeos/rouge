---
id: T2533
title: Menu bar: Open <Area> Settings item in every status menu (Wi-Fi, Bluetooth, Sound, etc.)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T04:37Z
---

## Goal

Owner, 2026-12-28: ensure every menu bar status menu can open the corresponding pane in the Settings app directly.

Sound (T2222) and Battery (T2223) already have a Settings link; add the same pattern consistently across Wi-Fi ('Open Wi-Fi Settings…' / 'Wi-Fi Settings…'), Bluetooth ('Open Bluetooth Settings…' / 'Bluetooth Settings…'), and all other menu bar status menus (e.g. input/keyboards, Control Center sections where applicable).

Coordinate deep-link page identifiers with apps-coordinator (T498) so each menu opens or brings forward the Settings window directly to the matching section.

## Done when

- [ ] Wi-Fi, Bluetooth, Sound, Battery, and every other relevant menu bar status menu include a consistent bottom action to open the corresponding Settings section
- [ ] Clicking the item launches Settings (or raises the existing Settings window) directly to that section
- [ ] Deep-link section contract is aligned with apps-coordinator (T498) and covered by tests

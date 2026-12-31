---
id: T2533
title: Menu bar: Open <Area> Settings item in every status menu (Wi-Fi, Bluetooth, Sound, etc.)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
---

## Goal

Owner, 2026-12-28: ensure every menu bar status menu can open the corresponding pane in the Settings app directly.

Sound (T2222) and Battery (T2223) already have a Settings link; add the same pattern consistently across Wi-Fi ('Open Wi-Fi Settings…' / 'Wi-Fi Settings…'), Bluetooth ('Open Bluetooth Settings…' / 'Bluetooth Settings…'), and all other menu bar status menus (e.g. input/keyboards, Control Center sections where applicable).

Coordinate deep-link page identifiers with apps-coordinator (T498) so each menu opens or brings forward the Settings window directly to the matching section.

## Done when

- [x] Wi-Fi, Bluetooth, Sound, Battery, and every other relevant menu bar status menu include a consistent bottom action to open the corresponding Settings section
- [x] Clicking the item launches Settings (or raises the existing Settings window) directly to that section
- [x] Deep-link section contract is aligned with apps-coordinator (T498) and covered by tests

## Log

- 2026-12-29T04:38Z assigned: t2533-settings-rows
- 2026-12-29T04:38Z started
- 2026-12-29T04:39Z Agreed with the apps coordinator: the first pages are wifi, bluetooth and keyboard. The desktop makes the rows and the lists; the apps team makes the pages in Settings. A row shows only once its page is there.
- 2026-12-29T04:39Z Lists pushed for the apps team (437ce70c0d). apps/settings is theirs, per the coordinator.
- 2026-12-29T04:39Z Lists pushed for the apps team (437ce70c0d). apps/settings is theirs, per the coordinator.
- 2026-12-29T04:42Z Code, unit tests and part settings-rows at dfb5c4c29e; hosted arm64 job gh-52450753475 (clean, two faults, pictures).
- 2026-12-29T04:44Z The apps team brings the Wi-Fi, Bluetooth and Keyboard pages to Settings. The rows are in their first test run.
- 2026-12-29T05:24Z arm64 gh-52455149850 passed with both faults seen red; x86_64 clean run gh-52456210123 started at 3805cc1908.
- 2026-12-29T05:35Z Done at 3805cc1908: arm64 gh-52455149850 and x86_64 gh-52456210123 (112 PASS, 0 FAIL) passed; both faults seen red. Reported to kit-coordinator; apps/settings is the apps team's part.
- 2026-12-29T05:38Z Joined into kit/joint-70 (the seventieth). Every status menu leads to its page of Settings as soon as that page is built: Sound and Battery now, Wi-Fi, Bluetooth and Keyboard with the pages the apps are bringing.
  - Checked on both processors: 112 checks on x86_64, both faults seen red on arm64.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:39Z checked: Wi-Fi, Bluetooth, Sound, Battery, and every other relevant menu bar status menu include a consistent bottom action to open the corresponding Settings section
- 2026-12-30T05:39Z checked: Clicking the item launches Settings (or raises the existing Settings window) directly to that section
- 2026-12-30T05:39Z checked: Deep-link section contract is aligned with apps-coordinator (T498) and covered by tests
- 2026-12-30T05:39Z done

## Result

Every status menu has a row that opens its page in Settings, Sound's included. On main; read by the coordinator in main's own green runs 52678060022 (kit) and 52671021395 (desktop), both processor types.

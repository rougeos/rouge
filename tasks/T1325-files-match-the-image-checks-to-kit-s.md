---
id: T1325
title: Files — Match the image checks to Kit’s new launch entry at the T1315 pin
status: queued
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T07:54Z
parent: T1323
---

## Goal

Keep Files installable when the image takes the Kit change for callers that exit early (T1315). The eighth tree in T1321 still uses the old entry.

The entry generated at 986308427 replaces DBusActivatable=true with X-Rouge-OnBus=true. The Files element requires the former. The desktop entry checker rejects the latter as unknown.

Coordinate the exact spelling and timing with Kit. The Files manifest, the Exec argument --files %F, the directory type, the bus service and the user unit are unchanged.

## Done when

- [ ] Check the exact entry generated for Files at the matching Kit revision and keep the current check until then.
- [ ] Accept the new key with the agreed values in the correct group. Keep negative tests for unknown keys, wrong values and misplaced keys.
- [ ] Update the launch guidance. Verify installed directory opening and direct bus activation separately, including the delivery check in the image.

## Log

- 2026-12-24T07:54Z assigned: t245-app-delivery
- 2026-12-24T07:54Z Read by the coordinator. It goes with the first desktop pin that has T1315, after T1321, in the same commit as the pin:
  - os/elements/apps/files.bst asks for the new key's line, and for no DBusActivatable line.
  - os/tools/desktop-entries-check gets the key with the value true only, in the entry's own group, with its negative tests.
  - os/docs/apps.md and os/docs/desktop-entries.md say how a launcher starts such an app.
  - The image test starts Files by gio launch from a script that ends at once (T1315's fault), and by the bus, as two checks.

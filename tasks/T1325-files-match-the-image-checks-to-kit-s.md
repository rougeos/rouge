---
id: T1325
title: Files — Match the image checks to Kit’s new launch entry at the T1315 pin
status: done
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T08:17Z
parent: T1323
---

## Goal

Keep Files installable when the image takes the Kit change for callers that exit early (T1315). The eighth tree in T1321 still uses the old entry.

The entry generated at 986308427 replaces DBusActivatable=true with X-Rouge-OnBus=true. The Files element requires the former. The desktop entry checker rejects the latter as unknown.

Coordinate the exact spelling and timing with Kit. The Files manifest, the Exec argument --files %F, the directory type, the bus service and the user unit are unchanged.

## Done when

- [x] Check the exact entry generated for Files at the matching Kit revision and keep the current check until then.
- [x] Accept the new key with the agreed values in the correct group. Keep negative tests for unknown keys, wrong values and misplaced keys.
- [x] Update the launch guidance. Verify installed directory opening and direct bus activation separately, including the delivery check in the image.

## Log

- 2026-12-24T07:54Z assigned: t245-app-delivery
- 2026-12-24T07:54Z Read by the coordinator. It goes with the first desktop pin that has T1315, after T1321, in the same commit as the pin:
  - os/elements/apps/files.bst asks for the new key's line, and for no DBusActivatable line.
  - os/tools/desktop-entries-check gets the key with the value true only, in the entry's own group, with its negative tests.
  - os/docs/apps.md and os/docs/desktop-entries.md say how a launcher starts such an app.
  - The image test starts Files by gio launch from a script that ends at once (T1315's fault), and by the bus, as two checks.
- 2026-12-24T07:59Z From the apps coordinator (T1326): test G8 expects gio open /usr to end with 2 and the refusal's text. With the new Exec line the caller may be gone before the program refuses.
  - So the exact refusal (D504, NotInHome) is asked over the bus by a caller that waits. The Exec way is judged by what is seen: no window for /usr and the same process as before, then a window for a folder in Home.
- 2026-12-24T08:00Z Held with T1315 (kit coordinator): a caller that waits must still be told of a refusal (D504), so the entry of Files may keep DBusActivatable. G8 and both checks stay as they are until the final form is known. My two earlier entries here wait for it too.
- 2026-12-24T08:05Z For the image's test, from the apps coordinator (T1326): one direct Open over the bus with a folder in Home and /usr together, while a window is open. Expected: NotInHome, and the same window, folder and selection; then a valid single folder as the control.
- 2026-12-24T08:17Z Nothing changes here: an app that opens only what is in a place of its own keeps its present entry, so that a refusal reaches a caller that waits (Kit, T1315). Files is the only such app. Both checks and G8 stay as they are.
- 2026-12-24T08:17Z checked: Check the exact entry generated for Files at the matching Kit revision and keep the current check until then.
- 2026-12-24T08:17Z checked: Accept the new key with the agreed values in the correct group. Keep negative tests for unknown keys, wrong values and misplaced keys.
- 2026-12-24T08:17Z checked: Update the launch guidance. Verify installed directory opening and direct bus activation separately, including the delivery check in the image.
- 2026-12-24T08:17Z done

## Result

Not needed: Kit settled that Files keeps its launch entry, so no check of the image changes. Opening a folder outside Home together with one inside is added to test G8 with the next pin (T1321).

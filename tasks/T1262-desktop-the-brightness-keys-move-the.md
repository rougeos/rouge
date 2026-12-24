---
id: T1262
title: Desktop: the brightness keys move the light and show the overlay
status: in-progress
owner: t1262-brightness-keys
area: kit
created: 2026-12-24
updated: 2026-12-24T05:54Z
---

## Goal

The brightness service (T601, D300) is on main: `com.rougeos.Power` sets the display's and the keyboard's light. The keys do nothing yet, because no part of the desktop tells the service.

The menu bar's program already gets the volume keys and shows the overlay for them (T555). It does the same for the four brightness keys: it asks the service for a step, and shows the level that the service answers in the overlay that the owner settled.

The owner, 2026-12-22, on the overlay with its six kinds (T194): "Ok that's much better. Ship it."

The owner, 2026-12-24, on T601: "we'll have a setting to disable automatic brightness" and "we'll remember keyboard brightness per user". Both are the service's; the first has its reader in T1137, which is tried here against the real service.

## Done when

- [ ] Each of the four keys moves its light by one of 16 steps through the service, held keys included, and the overlay shows the level that the service answers.
- [ ] On a computer without that light, or without the service, a key shows nothing and nothing waits.
- [ ] A change that automatic brightness makes shows no overlay.
- [ ] Checked against the real service with an invented light, on both processors, with T1137's switch read and set in the same check.
- [ ] Pictures of both overlays, light and dark wallpaper, looked at by the coordinator.

## Log

- 2026-12-24T05:47Z assigned: t1262-brightness-keys
- 2026-12-24T05:48Z started
- 2026-12-24T05:48Z Read the brief, the service's README and interface; branch kit/t1262-brightness-keys from origin/main.
- 2026-12-24T05:54Z Built on kit/t1262-brightness-keys (keys, pill, stand-in checks, canvas entries); types and plain tests pass on the Mac. Lock screen: none exists yet, so the keys work as the volume's do. Real service: hosted jobs gh-51521689325 (arm64) and gh-51521697924 (x86_64) running, with a trial-only change of the box (reverted).

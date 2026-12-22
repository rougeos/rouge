---
id: T562
title: Make Files open with the approved window from the desktop and service
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T18:23Z
blocked: Waiting for Kit T561 to land support for the window settings in the app manifest. The T552 activation checks continue with explicit flags.
parent: T117
---

## Goal

Use the T561 Kit manifest fields for the approved 980 by 600 initial size and hidden title bar. The generated desktop and service commands currently omit both flags. Keep the minimum size and leave the generated files untouched.

Check with the image team before the first Files pin. Update the app’s runtime notes from T559 as needed.

## Done when

- [ ] A normal launch and a window opened by activation both use the approved size and title bar without command-line overrides. Check a generated desktop entry and user unit.
- [ ] Verify the change on main and notify Kit T299 and OS T519 of the revision and any remaining prerequisites.

## Log

- 2026-12-22T18:23Z blocked: Waiting for Kit T561 to land support for the window settings in the app manifest. The T552 activation checks continue with explicit flags.

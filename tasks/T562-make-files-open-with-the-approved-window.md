---
id: T562
title: Make Files open with the approved window from the desktop and service
status: in-progress
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T19:06Z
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
- 2026-12-22T18:34Z Confirmed test/check.py reads --size from the start script. When T561 lands, read kit.size in the check as part of moving both scripts to the manifest. Verify kit.titleBar and preserve the minimum size too.
- 2026-12-22T19:04Z started: Move the existing window settings and check generated launchers with T552.
- 2026-12-22T19:04Z Kit T561 is on main at 266e8305. The launch settings are supported for desktop, service and manual starts. Kit verified overrides on both architectures.
- 2026-12-22T19:04Z unblocked: Kit T561 is available. Proceed with the manifest change and generated launch tests.
- 2026-12-22T19:04Z Created a separate worktree from origin/main e72132b9 with T561 and signed local merge f3259333 of Files lifetime 25a3298d. No conflicts. T559 is not in this base. Kit supports size=None in the headless launcher to omit the size flag.
- 2026-12-22T19:06Z Moved window size and title bar into the manifest and removed the flags from dev, start and all Files test launches. An offline Linux workspace passed type checking, 28 unit checks, 28 window checks and 21 lifetime checks. The real window was 980 by 600 on both ordinary and windowless activation and both reopens. Built the headless compositor to verify its decoration state independently.

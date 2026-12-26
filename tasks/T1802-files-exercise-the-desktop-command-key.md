---
id: T1802
title: Files — Exercise the desktop Command key in the focused browser test
status: in-progress
owner: Files shortcut test agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:45Z
parent: T1801
---

## Goal

Kit’s new key mapping depends on the desktop. The current fixtures infer it from the host OS (T1801). A Linux test in plain Node has no native desktop flag, so it would only check Control.

Use the existing recording host to exercise Command in the actual focused browser. Keep the test for other desktops and check that the embedded browser uses its own registry. Coordinate landing with Kit T1796.

## Done when

- [ ] Demonstrate the difference on the published Kit revision. Check that Command-W closes only the focused window and Control-W cannot stand in for it on the desktop. Preserve navigation and ordinary Linux coverage. Change only the Files test.
- [ ] Rerun the relevant tests with clean dependencies. Review the Linux results on both architectures and compare the landed Files test with the reviewed change.

## Log

- 2026-12-26T21:45Z started
- 2026-12-26T21:45Z Kit bbb462095 consults isCommandLogo on the active host outside Darwin. The recording host omits it, so ordinary Linux tests only reach Control. The focused browser can supply the desktop flag directly, and the embedded navigation test already has its own command registry.

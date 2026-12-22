---
id: T561
title: An app's window size and title bar come from its package file, however it is started
status: done
owner: app lifetime agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:03Z
---

## Goal

An app's first window takes its size and its title bar from flags on the command that starts it (`kit-react start --size 980x600 --title-bar hidden`), written in the app's package scripts. The files generated for the image (the desktop entry and the unit) start the app without them, so the Files app would open at the framework's default size with a title bar it does not want. Found on 2026-12-22 by the Files agent, from the generated service files.

What blocks: packaging Files in the image (the apps side's T519).

The smallest example: apps/files/package.json has `kit.minSize` in its `kit` field but the size and the hidden title bar only as flags in its scripts.

The fix is in the framework, not in the generated files: an app says its window's first size and its title bar in its package file's `kit` field, beside the minimum size, and every way of starting it reads them: the launcher, the desktop entry, the unit, a start by the bus, a second launch that opens a window in a kept app. A flag still overrides, for development.

## Done when

- [x] The kit field holds the first size and the title bar; the launcher reads them, and a flag overrides; an unknown or malformed value is refused with a message naming the field
- [x] A window opened by a second launch in a kept app, and one opened after a start with no window, has them too, with a check for each way of starting
- [x] The generated service files need no window flag; the Files package file and the menu bar's move to the field (told to the apps coordinator, who changes Files); kit/docs/changes.md and app-structure.md say it; landed on a run the coordinator read

## Log

- 2026-12-22T18:23Z Read: the launcher's names are --size WxH and --title-bar shown|hidden (cli.mjs, launch.mjs), and the native module reads KIT_TITLE_BAR (kit_core::backend::TitleBar).
  - Proposed to the coordinator: kit.size [width, height] and kit.titleBar 'shown' | 'hidden'.
  - Order: the flag, then the field, then KIT_TITLE_BAR, then kit's default.
  - Each way of starting is a kit-react start that reads the declaration, the unit's included, so the generated files need no window flag.
  - Waiting for the coordinator's word on the names before building.
- 2026-12-22T18:24Z The fields are settled between the agent and the coordinator: kit.size, [width, height] in points like kit.minSize and at least it on each side, and kit.titleBar, shown or hidden; a malformed value is refused naming the field. The order for each value: the flag, then the field, then the environment (the title bar only, as today), then the framework's default (1000 by 760, shown). Every start goes through the launcher, so the generated files carry no window flag. One check for each way of starting.
- 2026-12-22T18:31Z Built on kit/t561-window-manifest, cd56453d, pushed [skip ci].
  - kit.size and kit.titleBar are read and checked in declaration.mjs. The launcher takes the flag, then the field, then KIT_TITLE_BAR, then kit's default (windowOf).
  - Kit's template and the Files and Messages prototypes moved to the fields, with their checks (template/test/check.py, prototypes/test/windows.py) reading kit.size. The Tasks app declares them too.
  - Checks: the launcher's node tests (fields, order, malformed values, no window flag in the service files); lifetime.sway.declared.{start, flag, windowless, reopen}; lifetime.ours.declared.{start, reopen, flag}; launches.activated.declared-size.
  - Docs: changes.md (Act), app-structure.md, shell-surfaces.md, protocol.md, environment.md, making-an-app.md.
  - Remote job 20261222-183123-2b8b submitted.
- 2026-12-22T18:33Z Built on its branch, its remote job running. The fields, the order (a flag, then the field, then the environment, then the default) and one check for each way of starting are in. The restore of a size the app kept is its own task (T565). The base's play list and Files' own check still pass the flags, which keep working; their coordinators are told.
- 2026-12-22T18:43Z Remote job 20261222-183123-2b8b at cd56453d passed, 124 s.
  - cargo check --locked of the node host finished; addon built; type check passed; the launcher's node tests 26, 26 pass.
  - lifetime, launches, template and prototype-windows: 84 PASS, no FAIL, no UNJUDGED.
  - New lines, all PASS: lifetime.sway.declared.{start 520x340, flag 600x400, windowless 520x340, reopen 520x340}; lifetime.ours.declared.{start and reopen 520x340 undecorated, flag 520x340 decorated}; launches.activated.declared-size 520x340.
  - Our compositor built there; the lifetime part run again under it: the same lines PASS.
  - Waiting for the coordinator's word for the workflow run.
- 2026-12-22T18:46Z Merged main (c13c7949; only kit/docs/changes.md conflicted, both sides kept) with [x86_64-now]. The push started workflow run 51139930792.
- 2026-12-22T19:02Z Workflow run 51139930792 at c13c7949 passed, every job green on arm64 and x86_64 (macOS not run: no Rust changed).
  - No FAIL line in any job. The launcher's tests 26/26 on both.
  - The declared lines pass on both, our compositor's on arm64.
  - UNJUDGED only the 11 known compositor lines on x86_64. KNOWN only T444's three and T098's one.
  - Reported to the coordinator for landing.
- 2026-12-22T19:02Z checked: The kit field holds the first size and the title bar; the launcher reads them, and a flag overrides; an unknown or malformed value is refused with a message naming the field
- 2026-12-22T19:02Z checked: A window opened by a second launch in a kept app, and one opened after a start with no window, has them too, with a check for each way of starting
- 2026-12-22T19:03Z checked: The generated service files need no window flag; the Files package file and the menu bar's move to the field (told to the apps coordinator, who changes Files); kit/docs/changes.md and app-structure.md say it; landed on a run the coordinator read
- 2026-12-22T19:03Z done

## Result

An app's first window size and its title bar come from its package file (kit.size and kit.titleBar), however it is started.

On main as 266e8305, from run 51139930792 at c13c7949, read by the coordinator: every job that ran passed on both architectures, no FAIL. The declared size (520 by 340) is seen for a plain start, a start with no window then opened, a close and reopen, and a start by the bus, on both architectures; under our compositor (arm64) the title bar is hidden at start and at reopen, and a flag shows it over the field. The generated service files carry no window flag.

The kit template and the Files and Messages prototypes moved to the fields. Files' own package file is the apps side's (their T562); the base's play list still passes the flags, which keep working. Restoring a size the app kept is T565.

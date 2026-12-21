---
id: T163
title: Messages: equal space above and below the compose button, and the header's name on the line of the button and the lights
status: done
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:16Z
---

## Goal

The owner, 2026-12-18, on the Messages prototype after the compose button landed (T153): "Messages: compose button looks good.

We need to have the same spacing under the button before the bar that we have above the button. Bar is too low.

We also need to find a way to align the text (name) in the header with the button (and window controls)."

## Done when

- [x] The space between the compose button's bottom edge and the search field's top edge equals the space between the window's top edge and the button's top edge;
  - the search field moves up, the button and the lights do not move; a check measures the two spaces
- [x] The name in the thread's header is on the same horizontal center line as the compose button and the window's lights; a check measures it;
  - how the header's height and the thread under it changed is stated
- [x] Nothing else in the window changes; light and dark, both layouts where the button shows; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:01Z started
- 2026-12-18T07:14Z Local, Linux build machine: prototypes behaviour 156 PASS with all T163 checks passing (centres 34/34/34; 8 above and 8 under the button; header 20 to 48, first message at 48);
  - picture checks at scales 1 and 2: checks.mjs pass, window-layout 38 PASS (the new one-centre-line and even-space-round-compose fail on the before pictures, 126 vs 122 and 18 vs 8, as they should), blur 32 light and dark.
  - One check measured the old layout: window-layout's no-toolbar-line sampled 60 pt into the sidebar, now inside the search field;
  - it reads between the window's edge and the field there. materials.follow-first-frame / follow-recorded (T135's timing checks) failed under a load of about 8;
  - an A/B in one session (main's Messages.tsx against T163's, twice each) had main fail once and T163 pass both: load, not this change. Committed (signed) and pushed on kit/t158 after T158's commit.
- 2026-12-18T07:30Z Run 50246481651 on cb0248d (kit/t158: T158 + T163) passed: every arm64 job (behaviour shards, pictures, conformance, unit) and the macOS build;
  - x86_64 pictures, unit and behaviour-1 passed, its conformance and behaviour shards 2 and 3 still running when read (x86_64 does not decide a run). Ready for the coordinator; not marked done.
- 2026-12-18T07:32Z Landed on main as fd609036 with T158.
  - Rendered from main on the Mac's GPU renderer and looked at in dark: the contact's name, the compose button and the lights are on one line; the space under the button equals the space above it.
- 2026-12-18T08:16Z checked: The space between the compose button's bottom edge and the search field's top edge equals the space between the window's top edge and the button's top edge;
  - the search field moves up, the button and the lights do not move; a check measures the two spaces
- 2026-12-18T08:16Z checked: The name in the thread's header is on the same horizontal center line as the compose button and the window's lights; a check measures it;
  - how the header's height and the thread under it changed is stated
- 2026-12-18T08:16Z checked: Nothing else in the window changes; light and dark, both layouts where the button shows; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:16Z done

## Result

On main (fd609036). Equal space above and below the compose button; the header's name on the line of the button and the window's lights.

Main's run 50251534595 on b9b31acd passed (arm64 and macOS; the x86_64 build too; x86_64 tests did not run there, see T152). Looked at on the Mac's GPU renderer in dark.

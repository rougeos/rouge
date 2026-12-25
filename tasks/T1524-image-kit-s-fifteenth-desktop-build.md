---
id: T1524
title: Image: Kit's fifteenth desktop build
status: done
owner: t1335-pin
area: os
created: 2026-12-25
updated: 2026-12-25T07:04Z
parent: T1335
---

## Goal

The image takes the desktop's fifteenth joint build, 8075b1da, on base/desktop-pin15.

It takes along:

- 20 s for the start of the units that start a compositor, since a start without a graphics card may wait 10 s for one.
- base/module-once (T1491): this branch's run is its proof.
- base/kernel-reach (T513), so that main gets one run for both.

## Done when

- [x] The pins are at 8075b1da and a full run is green
- [x] Both image jobs say kit_module_packed=yes
- [x] The coordinator read the head before the push, and the run after it

## Log

- 2026-12-25T05:58Z started
- 2026-12-25T05:59Z Prepared on base/desktop-pin15 from origin/main (afa74ace1), head e3154e65e, committed and not pushed.
  - base/module-once (f3333b51f) and base/kernel-reach (f87eac233) merged, no conflict.
  - The 12 elements are pinned at 8075b1da; no Cargo.lock changed, so no crate digest changes.
  - rouge-session@.service: TimeoutStartSec=20, and StartLimitIntervalSec 90 to 120: three hanging starts now take up to 93 s, and a fourth would not be refused within 90.
  - own-elements check, the harness and unit tests, service-check-test and the lint job's self-tests pass. Nothing built.
- 2026-12-25T06:00Z The coordinator read the head; base/desktop-pin15 is pushed at e3154e65e, once, with no job word; one full run, 51736004071.
- 2026-12-25T07:04Z Run 51736004071 is green and read by the OS coordinator: 254 checks pass, 6 are recorded, none fail; 62.5 minutes. The pictures of the desktop, the launcher and the text page are right. Both image jobs handed over the framework's module.
- 2026-12-25T07:04Z checked: The pins are at 8075b1da and a full run is green
- 2026-12-25T07:04Z checked: Both image jobs say kit_module_packed=yes
- 2026-12-25T07:04Z checked: The coordinator read the head before the push, and the run after it
- 2026-12-25T07:04Z done

## Result

The desktop's fifteenth version is in the image, on main since 2026-12-25, in one landing with the kernel's closed log (T513) and the module taken over from the branch's run (T1491).

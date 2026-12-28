---
id: T2420
title: Compositor: read a first drag on a real graphics chip with an empty shader cache
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T15:29Z
---

## Goal

T2411 found that a window's first drag stands still for 115 to 300 ms on the software driver, which compiles the title bar's blur again for another picture size.

A person's screen is not drawn with that driver. That a real chip's driver does not do the same is what we know of such drivers, and nobody has measured it.

For the lab machine's next free time. It blocks nothing.

- Move `~/config/cache/mesa_shader_cache` aside and start the session again.
- Send `{"cmd":"card_times","mode":"off","slow":true}` on the compositor's control socket, drag a window with our title bar once, then send `{"cmd":"card_times"}`.
- Do the same once more with the cache kept.
- Put the first cache folder back.

## Done when

- [ ] The longest wait of a motion in a first drag is read on the Intel test machine, with an empty shader cache and with the kept one
- [ ] The cache folder is back in its place
- [ ] The result is in T2411's log, and a stop over 100 ms has a task of its own

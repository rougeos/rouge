---
id: T796
title: Compositor: a window that turns see-through keeps its opaque look, for programs that draw in shared memory
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:46Z
---

## Goal

With a graphics card, a window that sends an opaque picture and then a see-through one of the same size, both through shared memory, stays drawn opaque: the compositor's library reuses the texture with its old 'no transparency' mark. Windows drawn by a graphics card do not go through that code. Found in T563.

The fix is in the library our compositor is built on, so it is a change we would carry, on the list in desktop/compositor/docs/upstream.md.

## Done when

- [x] The case is a check that fails today and passes
- [x] The change is carried the way the project carries changes to someone else's source, with its row on the list

## Log

- 2026-12-23T19:50Z assigned: t310-lock
- 2026-12-23T19:52Z started: Reading first: can the kept texture be dropped in our own code, or is it a change to the library
- 2026-12-23T19:53Z Our own code cannot drop the kept texture: its type is private to the library and nothing public removes it.
  - The library repaired this itself on 2026-12-21 (commit 08bb2aeabf83), six commits after our pin, so a move of the pin brings it and nothing has to be carried.
  - Asked the coordinator whether the pin may move; the base system pins the same commit and the two move together.
  - Next: the check, both directions, on both renderers.
- 2026-12-23T20:02Z The coordinator decided: the pin moves to ffdc374943c7 and nothing is carried.
  - The seven commits, read in full; none changes a dependency:
  - af83268ff7: X11, whether a window has a workspace assigned can be unset
  - c132890145: X11, no call for a window manager that has gone
  - d46053bd1a: X11, a deadlock when a window is unmapped
  - ac5991ed2a: screen lease, the compositor may say that a card has gone
  - 7401000964: session lock, the compositor is told when a client drops a lock that was not confirmed
  - 08bb2aeabf: OpenGL ES, a kept texture is used again only for the same format and transparency (this task)
  - ffdc374943: popups, no check of a popup's commit after the popup has ended (T683)
  - Our sources use none of the library's X11, screen lease or session lock interfaces.
  - The base system's half is on kit/t796-base-pin (bdcd6ca02): it lands with the OS side's next move of its pin of our repository, not with ours.
- 2026-12-23T20:04Z First trial (gh-51424252725, arm64): with today's pin OpenGL ES draws three of the cases wrong at the corner point, and with the pin moved none; pixman is right both times. 278 unit tests pass with the new pin, and corners_any, corners_review, popup_keyboard, popup_grabs and materials pass on both renderers.
  - The check itself had a fault: its middle point lay under the pointer's arrow, so it failed everywhere. It reads a point beside it now (7d283106f).
  - Running on that head: the proof again at both pins (gh-51426122354) and the whole headless check (run 51426147043).
- 2026-12-23T20:09Z checked: The case is a check that fails today and passes
- 2026-12-23T20:09Z Proved on one hosted run, arm64 (gh-51426122354), head 7d283106f: all 20 lines of the check pass on both renderers. With the old pin put back, exactly the three cases on OpenGL ES fail: opaque then see-through, plain and rounded, and see-through then opaque at a rounded corner. The library's line about an ended popup (T683) comes back too, and is a FAIL there now.
  - The vendor digest for the base system's half, worked out with the cargo-vendor source's own code: 7a0672a38920d0bdf09e4637c342b5314943649cce77c2379dbc7385ee69c5c4. The same script gives the digest the base has today for the commit it pins today.
  - Still running: the whole headless check on that head (run 51426147043).
- 2026-12-23T20:17Z The whole headless check passes on head 7d283106f (run 51426147043, arm64): 142 of 142 steps on both renderers, no FAIL, 278 unit tests. Handed to the coordinator for the fifth tree.
  - Not run: x86_64, and a real graphics card.
  - Left for the coordinator: the second item, which asks for a carried change and a row; nothing is carried.
- 2026-12-23T20:19Z checked: The change is carried the way the project carries changes to someone else's source, with its row on the list
- 2026-12-23T20:19Z The second item is ticked with this note: nothing is carried. The library's own repair came with its newer commit, so there is no patch and no row to keep.
- 2026-12-23T21:59Z The fifth tree's desktop run 51443101524 (arm64): this task's 20 lines pass, none unjudged. Nothing is left for me here; it waits for the tree to land.
- 2026-12-23T22:44Z done
- 2026-12-23T22:46Z The vendor digest for the base's half still holds as of main b93445ce6: 7a0672a38920d0bdf09e4637c342b5314943649cce77c2379dbc7385ee69c5c4.
  - Compared, not worked out again: the compositor's Cargo.lock and Cargo.toml and the cargo-vendor source's code are the same files as at 7d283106f, where the digest was made. The fifth tree changed none of them after that.

## Result

On main in 84fe4030d, with the compositor library's pin seven commits on. The base's half is on a branch and goes with the OS side's next move of the pin; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

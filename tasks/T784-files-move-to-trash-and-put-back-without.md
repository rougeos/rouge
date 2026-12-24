---
id: T784
title: Files — Move to Trash and put back without overwriting
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
parent: T723
---

## Goal

For the Home-only proposal in T721, Files needs a reversible move to the protected Home Trash from T724. Agree on the smallest operation with Apps. Start with generated files in a disposable Home.

Two items can have identical names. An occupied name, a changed original folder or an unsupported volume must never destroy either item.

## Done when

- [x] Cover exact filename bytes, same-volume moves, repeated names, links and conflicts. Preserve the source on refusal.
- [x] Expose failures and recovery information to Files for Undo and Put Back. Leave UI, permanent deletion and the portal permission separate.

## Log

- 2026-12-23T12:13Z assigned: t641-rename
- 2026-12-23T12:16Z started
- 2026-12-23T12:16Z The shape is with the Files side for agreement, then goes to the coordinator, before any code. Three calls over an open Trash folder: move to the Trash (the record written first, then the move that never replaces, under the next free name), put back (only if the name is free, then the record removed), and read one record. The layout is the freedesktop Trash specification's, as tried in T724.
- 2026-12-23T12:18Z Agreed with the Files side; the design is with the coordinator, no code yet.
  - One item a call. Files lists the Trash itself, from files/, and reads a record on demand.
  - Files asked how a replaced folder or a name used again in the Trash is told after a restart. Proposed: the record also holds the identities of T794, of the original folder and of the item, on lines other programs ignore.
  - A record that cannot be removed after a restore still answers restored.
  - It follows T794.
- 2026-12-23T12:19Z The coordinator accepted the design (a message between agents), the two identity lines and the numbered name inside the Trash with it. The lines carry a name of ours. A check is added: a record written by another program, without those lines or with a path outside Home, is read and says what is missing. Order: T794, this, then T800 (copy between open folders).
- 2026-12-23T12:31Z Written over T794, committed in the worktree only, not compiled: the three calls in the core with 19 checks, the Node binding, the package with 9 tests, the README.
  - The record of another program, without our lines or with a path outside Home, is read and says what is missing.
  - Found while writing: a very long name that is not text would have been cut to nothing; it is cut where the room ends.
  - Types pass. It waits, as T794, for T726 on main and the build machine.
- 2026-12-23T12:36Z Pushed: kit/t784-trash at 0f41e691a, over T794's branch. Types pass; the Rust is not compiled yet. One remote job covers both.
- 2026-12-23T12:43Z The hosted run 51333901588 failed to compile on arm64 and macOS: two calls in the Node binding were ambiguous beside a method of the binding library. The core compiled on both; no test ran.
  - Fixed and pushed at 4953d0877. The coordinator is asked for another run.
- 2026-12-23T12:45Z The coordinator asked me to start the second hosted run: kit/t784-trash at b6118c59c, arm64 and macOS, with the checks on mounted btrfs and ext4.
- 2026-12-23T12:47Z Files (T819) prepares Undo and Put Back on these calls. Answered: compare the parent and the item with the record before putting back; the path is relative to the folder that holds the Trash.
  - The place of the Trash is the OS's to confirm (T783, queued).
  - Noted for the README: an item that is already in the Trash must not be moved to it again; nothing refuses that.
- 2026-12-23T12:55Z The apps' coordinator asks that the move to the Trash can be told which item is meant, as the way back can.
  - Written in the worktree, not pushed while the run goes: moveToTrash takes the item's identity and answers otherItem for another one under its name. Nothing changes without it.
  - The coordinator is asked whether it belongs to this task; my advice is yes.
- 2026-12-23T12:56Z The coordinator agreed that the expected item belongs to this task (a message between agents). It is written with its sentence in the README about what it does not hold, and is pushed once the running hosted run is read; that head then gets a run of its own.
- 2026-12-23T13:17Z Hosted run 51335576383 at b6118c59c: the Trash's checks pass on macOS, on ext4 and on btrfs, in arm64. The run failed on the identity on btrfs only (T794).
  - Head 6105c48f8 pushed: the expected item (answer otherItem), the btrfs repair, main merged. It waits for the coordinator's hosted run.
- 2026-12-23T13:54Z Hosted run 51341823495 at 6105c48f8 (kit/t784-trash) is read on arm64 and macOS; its x86_64 half is still running.
  - On btrfs and on ext4: 66 of 66 checks each, and an item keeps its identity when the volume is mounted again. exFAT and FAT answer unavailable, as meant.
  - The package's tests: 49 of 49 on Linux; on macOS 46 pass and 3 are skipped (Linux only).
- 2026-12-23T15:06Z checked: Cover exact filename bytes, same-volume moves, repeated names, links and conflicts. Preserve the source on refusal.
- 2026-12-23T15:06Z checked: Expose failures and recovery information to Files for Undo and Put Back. Leave UI, permanent deletion and the portal permission separate.
- 2026-12-23T15:06Z done

## Result

On main as eee2747e3, with T794. Run 51351437019 read by the coordinator: green on arm64, x86_64 and macOS but for one test of T625's, which is not in what landed. On btrfs and ext4 66 of 66 checks each; exFAT and FAT answer unavailable, as meant.

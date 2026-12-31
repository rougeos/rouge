---
id: T2087
title: Previews: a branch's Mac module is built on a hosted Mac, not on the owner's
status: done
owner: t2087-branch-module
area: kit
created: 2026-12-27
updated: 2026-12-27T16:12Z
parent: T673
---

## Goal

A preview of a branch that changes Rust needs its native module compiled on the owner's Mac: five minutes and over 2 GB of memory, one at a time, and none while memory is short.

On 2026-12-27 the preview of the progress ring (T1925) waited for that: its pictures were ready, and the Mac's memory was not.

Main's module is already built by the workflow `kit-mac-module` and fetched by worktrees (T673). A branch's is not: the workflow runs on `main` only.

- The same workflow, started by hand for a pushed branch, keeps the module under the branch's own inputs.
- A worktree takes it only if it stands on that pushed head.
- The trust stays what it is: only who may push to this repository can have it built, and an agent's branch is compiled on this Mac today as well.

## Done when

- [x] A worktree on the owner's Mac whose branch changes Rust opens its preview with a module that a hosted Mac built, without compiling here
- [x] What is taken is checked as today: the inputs' name, the digest, the stamp file by file, and that the branch's own pushed head made it
- [x] The two windows the owner uses every day still take no module from outside

## Log

- 2026-12-27T14:23Z started
- 2026-12-27T14:45Z assigned: t2087-branch-module
- 2026-12-27T15:05Z Built on kit/t2087-branch-module (head b131b6347), ready for the coordinator.
  - Linux job gh-52126309942: 83 tests, 0 failed; with the stamp's branch line taken out, 4 red, and another worktree took the branch's module.
  - On the Mac: 74 passed, 9 BuildMac not run there; 19 guards taken out one at a time, each caught.
  - Real run 52126580199 on kit/t2087-ring (T1925's head plus this): 3 min 33 s; fetched in 6 s as the branch's own, loaded in Node, 'Spinner: progress' drawn off-screen. Nothing compiled.
  - Not done: Open Preview itself (no window), and T1925's own branch has not merged this.
- 2026-12-27T15:34Z checked: A worktree on the owner's Mac whose branch changes Rust opens its preview with a module that a hosted Mac built, without compiling here
- 2026-12-27T15:34Z checked: What is taken is checked as today: the inputs' name, the digest, the stamp file by file, and that the branch's own pushed head made it
- 2026-12-27T15:34Z checked: The two windows the owner uses every day still take no module from outside
- 2026-12-27T15:34Z done
- 2026-12-27T16:12Z The task's two work folders are removed; the branches stay.

## Result

On main since this morning. A design preview whose branch changes compiled code takes a module that a hosted Mac built for that very branch, in about four minutes, and nothing is compiled on the owner's Mac.

The first real use was T1925: its pictures and its preview were made that way. The two windows used every day still take nothing from outside.

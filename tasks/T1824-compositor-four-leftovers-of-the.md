---
id: T1824
title: Compositor: four leftovers of the keyboard's layout
status: in-progress
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-26T23:56Z
parent: T1774
---

## Goal

Two readers of the base's half (T1776) also read the compositor's, desktop/compositor/src/layout.rs. The base's coordinator judged their points and passed on four. None is urgent.

- The computer's keyboard is taken back, so that the service answers with an empty layout. The desktop logs it and keeps the old layout. A person with none of their own goes on with it.
- A new keymap that cannot be applied leaves the new choice noted as taken. The same choice, read again, then does nothing.
- Where the folder with the person's keyboard cannot be watched, the first reading of it is left out too.
- The watch on the folder above, which is set while the person's folder is not there yet, stays after it is there. Every file that the base writes beside it then wakes the desktop, some of them every few seconds, for the whole session.

Example of the last: the storage figures are written anew while Settings shows them, and the desktop wakes for each although its keyboard has nothing to do with them.

## Done when

- [ ] A computer's keyboard that is taken back is taken back here too: a person with none of their own then types with the seat's own layout; seen red
- [ ] A keymap that could not be applied is tried again at the next reading of the same choice; seen red
- [ ] A person's keyboard is read at the start also where the folder cannot be watched
- [ ] The watch above the person's folder ends once the folder itself is watched, so that nothing else written there wakes the desktop; counted at rest

## Log

- 2026-12-26T23:54Z assigned: t1774-keyboard-layout
- 2026-12-26T23:54Z started
- 2026-12-26T23:56Z Four repairs committed on kit/t1824-layout-rest (0e2aaed9f); hosted arm64 run gh-52028118768 with unit tests, clippy, the layout steps and one fault per new behavior.

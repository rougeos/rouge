---
id: T1824
title: Compositor: four leftovers of the keyboard's layout
status: done
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-27T01:31Z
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

- [x] A computer's keyboard that is taken back is taken back here too: a person with none of their own then types with the seat's own layout; seen red
- [x] A keymap that could not be applied is tried again at the next reading of the same choice; seen red
- [x] A person's keyboard is read at the start also where the folder cannot be watched
- [x] The watch above the person's folder ends once the folder itself is watched, so that nothing else written there wakes the desktop; counted at rest

## Log

- 2026-12-26T23:54Z assigned: t1774-keyboard-layout
- 2026-12-26T23:54Z started
- 2026-12-26T23:56Z Four repairs committed on kit/t1824-layout-rest (0e2aaed9f); hosted arm64 run gh-52028118768 with unit tests, clippy, the layout steps and one fault per new behavior.
- 2026-12-27T00:22Z checked: A computer's keyboard that is taken back is taken back here too: a person with none of their own then types with the seat's own layout; seen red
- 2026-12-27T00:22Z checked: A keymap that could not be applied is tried again at the next reading of the same choice; seen red
- 2026-12-27T00:22Z checked: A person's keyboard is read at the start also where the folder cannot be watched
- 2026-12-27T00:22Z checked: The watch above the person's folder ends once the folder itself is watched, so that nothing else written there wakes the desktop; counted at rest
- 2026-12-27T00:22Z Ready for the coordinator: kit/t1824-layout-rest at cb07f0665. Hosted arm64 gh-52029150788: 463 unit, clippy clean, layout steps 241 PASS, 0 FAIL, 0 UNJUDGED.
  - Five faults, one a new behavior, each seen red. At rest, 50 files written beside the folder woke the loop once (52 times with the old watch).
  - Not done: no full desktop workflow run.
- 2026-12-27T00:45Z Read whole and accepted. It is in the thirty-fifth build's tree; it closes when that lands.
- 2026-12-27T01:31Z done

## Result

On main (bdbc2b254, the thirty-fifth build). A keyboard that the computer takes back is taken back here, a keymap that was refused is tried again, and nothing else written beside the folder wakes the desktop. The full desktop run is green on both processor types. A real keyboard and an image are still to come, with T1774.

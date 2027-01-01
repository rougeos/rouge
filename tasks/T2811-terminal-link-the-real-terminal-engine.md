---
id: T2811
title: Terminal — Link the real terminal engine into the installed framework
status: done
owner: t2811-term-link
area: os
created: 2026-12-30
updated: 2026-12-31T07:32Z
parent: T507
---

## Goal

A person opening Terminal needs to type into a shell and see its replies. Without its engine the control draws sample output and sends no keys.

Desktop 82 includes the control from T2721. Image 33 at a8f197308b has the build recipe for libghostty-vt (T2734). Its kit/node-host.bst still builds with hunspell, overlay-surfaces and web only. delivery/framework.bst copies that module into the framework apps receive.

When the desktop revision includes T2721, link the engine in the image build. See kit/docs/terminal.md and kit/crates/terminal-engine/build.rs for terminal-engine, KIT_VT_PREFIX and KIT_VT_LIBDIR.

T2722 covers permission to reach sessions. T507 covers the Terminal app and its installed trial.

## Done when

- [x] The native module in the installed framework uses the terminal engine from T2734 on both architectures. Its build and its licence check agree on the enabled features.
- [x] A check with the packaged module shows typed input reaches a program and the response changes the screen. Record the image and module revision for Apps to repeat in T507 and T2349.

## Log

- 2026-12-30T20:32Z started
- 2026-12-30T20:32Z Branch base/term-link from image 33's candidate: reading the element and the control from desktop 82.
- 2026-12-30T20:32Z assigned: t2811-term-link
- 2026-12-30T20:45Z Linking and a DL1 terminal check are on base/term-link (trial pin in its own commit); a run of the image with DL1, a run with the engine left out that must fail, and a 16 KiB kernel trial of the engine are going.
- 2026-12-30T23:49Z DL1's terminal check: with the engine the typed line reached the shell and the answer filled the screen; without it neither happened. The engine's tests passed on a 16 KiB kernel. A last run with the check's own closing step repaired is going.
- 2026-12-30T23:50Z Coordinator: accepted for image 34. In the installed system typed text reaches the shell and its answer changes the screen; without the engine the same check fails. The engine's own tests pass with 16 KiB pages. Open: the terminal itself on the M1's processor.
- 2026-12-30T23:50Z checked: The native module in the installed framework uses the terminal engine from T2734 on both architectures. Its build and its licence check agree on the enabled features.
- 2026-12-31T01:30Z Coordinator: the work is done and in image 34, whose full run is going. The agent has ended. Open is the terminal itself on an arm64 image.
- 2026-12-31T03:10Z Coordinator: waits for image 34, whose full run is at its last groups. Then the terminal is tried on its arm64 image.
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
- 2026-12-31T05:32Z The check that compiles with the image's features could not read them since the element keeps them in a variable; it failed and kept the kit workflow from x86_64. Repaired in the 84th build (617d2fde4c); whole run 52908809552 is going.
- 2026-12-31T05:47Z With the features read, the check compiled the terminal's engine for the first time and had no library for it. It now fetches it as the build job does (1f3376d636); tried alone in gh-52910990048 before the next whole run.
- 2026-12-31T05:52Z The check with the image's features passes with the terminal's library in place (gh-52910990048, arm64).
- 2026-12-31T07:32Z checked: A check with the packaged module shows typed input reaches a program and the response changes the screen. Record the image and module revision for Apps to repeat in T507 and T2349.
- 2026-12-31T07:32Z done

## Result

The installed Terminal control uses the real terminal engine, on both architectures.

Image 34 (1.20261231.10458, the desktop at c7b8a5e273): in its full run on main (52900441777) a packaged app typed into a program and the program changed the screen, on x86_64 (check DL1). The check with the features of the image passes on arm64 (gh-52910990048).

From image 35 on, an app gives `onInput` to `useTerminal`, not to the view. Terminal itself comes with image 36 (T2866).

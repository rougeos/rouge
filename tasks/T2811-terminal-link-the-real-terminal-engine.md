---
id: T2811
title: Terminal — Link the real terminal engine into the installed framework
status: queued
owner: unassigned
area: os
created: 2026-12-30
updated: 2026-12-30T20:29Z
parent: T507
---

## Goal

A person opening Terminal needs to type into a shell and see its replies. Without its engine the control draws sample output and sends no keys.

Desktop 82 includes the control from T2721. Image 33 at a8f197308b has the build recipe for libghostty-vt (T2734). Its kit/node-host.bst still builds with hunspell, overlay-surfaces and web only. delivery/framework.bst copies that module into the framework apps receive.

When the desktop revision includes T2721, link the engine in the image build. See kit/docs/terminal.md and kit/crates/terminal-engine/build.rs for terminal-engine, KIT_VT_PREFIX and KIT_VT_LIBDIR.

T2722 covers permission to reach sessions. T507 covers the Terminal app and its installed trial.

## Done when

- [ ] The native module in the installed framework uses the terminal engine from T2734 on both architectures. Its build and its licence check agree on the enabled features.
- [ ] A check with the packaged module shows typed input reaches a program and the response changes the screen. Record the image and module revision for Apps to repeat in T507 and T2349.

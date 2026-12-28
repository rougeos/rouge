---
id: T2308
title: Typing Chinese and Korean: fcitx5 and its engines in the image
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T06:13Z
parent: T1922
---

## Goal

The programs that turn typed letters into Chinese and Korean are in the image, built from source and as small as the design allows.

The owner chose fcitx5 with its engines (D263). Kit's page says how the desktop starts it and draws what it shows: desktop/compositor/docs/proposals/input-methods.md, section 16 lists what the base builds.

What is needed: fcitx5 with the engines for Korean, pinyin and zhuyin, their libraries, and to build them Boost (its `iostreams` part alone), nlohmann_json and Corrosion, which freedesktop-sdk does not have. About 70 MB with what is not used left out.

Not before the third piece of Kit's order. The Chinese word list stays a package of its own; whether it is shipped waits for the owner.

## Done when

- [ ] Each piece is an element from a pinned release, its downloads pinned as sources of their own, its license text in the image
- [ ] Left out by build switches: everything that draws windows, asks the internet, or starts by itself; no file that gives rights, no system service, nothing on the system bus
- [ ] What it adds is within what the image's size check allows, with the figure written down
- [ ] Korean, pinyin and zhuyin are typed in an image test, with the desktop's piece that uses it

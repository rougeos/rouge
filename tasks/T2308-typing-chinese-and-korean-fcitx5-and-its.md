---
id: T2308
title: Typing Chinese and Korean: fcitx5 and its engines in the image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T21:00Z
parent: T1922
---

## Goal

The programs that turn typed letters into Chinese and Korean are in the image, built from source and as small as the design allows.

The owner chose fcitx5 with its engines (D263). Kit's page says how the desktop starts it and draws what it shows: desktop/compositor/docs/proposals/input-methods.md, section 16 lists what the base builds.

What is needed: fcitx5 with the engines for Korean, pinyin and zhuyin, their libraries, and to build them Boost (its `iostreams` part alone), nlohmann_json and Corrosion, which freedesktop-sdk does not have. About 70 MB with what is not used left out.

Not before the third piece of Kit's order.

The Chinese word list is the one that comes with fcitx5 (owner, 2026-12-28, in T1922). It stays an element of its own, so that it can be replaced.

## Done when

- [ ] Each piece is an element from a pinned release, its downloads pinned as sources of their own, its license text in the image
- [ ] Left out by build switches: everything that draws windows, asks the internet, or starts by itself; no file that gives rights, no system service, nothing on the system bus
- [ ] What it adds is within what the image's size check allows, with the figure written down
- [ ] Korean, pinyin and zhuyin are typed in an image test, with the desktop's piece that uses it
  - Traditional Chinese from pinyin: OpenCC, marisa and chttrans, with zhuyin or before it

## Log

- 2026-12-28T13:04Z From Kit (T1922): what the base packages for typing Chinese and Korean, in three lots. The desktop's next step for a person, Korean, needs lot 1 only.
  - Lot 1, Korean: fcitx5 5.1.25 (373a3ad4983ac07054d6ce3967a59c356af942ec), LGPL-2.1-or-later. libhangul 0.2.0 (41c702f5d3581325b646ef6249f1f641b0427ae0), LGPL-2.1-or-later, its Hanja tables BSD-3-Clause. fcitx5-hangul 5.1.11 (ede437b2d38bcc37abf382d9136f3ccbf8e16c08), LGPL-2.1-or-later, its symbol table BSD-3-Clause.
  - To build lot 1 only: nlohmann_json 3.12.0, MIT.
  - Lot 2, Chinese by pinyin: libime 1.1.18 (53df6a248793f9a00c1769e658630de313f3e419) with its submodule KenLM at 4cb443e60b7bf2c0ddf3c745378f76cb59e254e5, both LGPL-2.1-or-later, small parts of KenLM BSD and others. fcitx5-chinese-addons 5.1.16 (4836e698890ec093dc8fe94506f1e2311ede171b), LGPL-2.1-or-later. OpenCC, Apache-2.0 (tried 1.1.9, newest 1.4.2). marisa, BSD-2-Clause or LGPL-2.1-or-later (tried 0.3.0, newest 0.3.1). Boost's iostreams alone, BSL-1.0 (1.61 or later, newest 1.93.0).
  - Lot 2's downloads, pinned as sources of their own by the SHA-256 in the projects' build files: lm_sc.arpa-20260629, dict-20260907 (the word list, a package of its own by the owner's answer), table-20240108; py_stroke-20250329, py_table-20121124.
  - Lot 3, zhuyin: libchewing 0.13.1 (on Codeberg now) with its submodule libchewing-data at bfba418ea8a4bd2fe10b9bf80b4bf81ec01af5f4, LGPL-2.1-or-later, its Rust crates MIT, Apache-2.0 or Zlib. fcitx5-chewing 5.1.13 (60096e8ef49df21de6c155d7a0785a58fcccb955), LGPL-2.1-or-later. To build only: Corrosion 0.6.1, MIT.
  - freedesktop-sdk 26.08.6 has everything else these need. fcitx5's switches are in section 16 of the page; its test add-ons are the exception: fcitx5-hangul and fcitx5-chewing ask for one of them (TestFrontend) even with their tests off. So they are built, and left out of the image. No patch.
  - GPL-2.0-or-later appears only in test files of fcitx5-hangul and fcitx5-chewing and in one Lua file of the Chinese add-ons. None of it goes into the image.
  - A hosted trial that builds lot 1 with those switches and types Korean with it is running. Its list of files, needs and sizes follows here.
- 2026-12-28T13:05Z The three lots are taken as the order of work. Korean first: its packages start once the desktop's trial has shown their files and sizes, for the nineteenth or twentieth image.
- 2026-12-28T13:08Z Lot 1 (Korean) was built and typed with on a hosted arm64 machine (gh-52300916008): 6 of 6 points as expected.
  - What it takes: fcitx5 5.1.25 (63 s to compile), libhangul 0.2.0, fcitx5-hangul 5.1.11, with the switches of the lots' message. fcitx5-hangul does not configure without fcitx5's add-on for tests, so that is built and left out.
  - What stays in the image: 70 files, 13.9 MB stripped, of 307 files installed. Four add-ons with their .conf: dbus, dbusfrontend, keyboard, hangul.
  - Of these, 4.6 MB can go too and was not tried without: usr/share/fcitx5/unicode, usr/share/fcitx5/data/quickphrase.d, usr/share/fcitx5/default. The largest that is needed is libhangul's table of Chinese characters, 6.5 MB.
  - Libraries it needs from the base: libexpat, libxkbcommon, libuuid, libsystemd, libstdc++, libgcc_s and the C library. No other.
  - No setuid file, and nothing for a bus, a session or a service is left in it.
  - Started as the compositor will start it: ready to type after 49 to 65 ms, a key answered in 0.4 ms, 12 to 17 MB of memory, nothing typed in its log. It types the same without the iso-codes file.
- 2026-12-28T14:17Z started
- 2026-12-28T14:33Z Lot 1 (Korean): elements and the image test G34 are written on base/typing-korean, not pushed. TEST/dev image only, with the compositor that will start it. A trial of the test's typing on Fedora's packages is queued for the shared build machine.
- 2026-12-28T14:33Z assigned: t2308-korean
- 2026-12-28T14:33Z Lot 1 (Korean): elements and the image test G34 are written on base/typing-korean, not pushed. TEST/dev image only, with the compositor that will start it.
- 2026-12-28T15:00Z Lot 1: committed on base/typing-korean, not pushed; no image built yet. G34's typing part was tried on Fedora 44's packages of the same versions, in the desktop's limits: Korean is typed also without unicode, quickphrase.d and default, so those 4.6 MB stay out, and with the Korean engine removed the point fails.
- 2026-12-28T15:06Z base/typing-korean is pushed (ae4c817e1; the test is renamed G37). First image run: 52321650074, with [integrity:G37] [lint] [aarch64].
- 2026-12-28T15:11Z G37's other points shown red once without an image, in throwaway containers: one file more, one file less, an empty license text, a setuid bit, a setgid bit, and user namespaces limited to 0 (in a namespace made for that trial). Left after run 52321650074: the size in the image and the running program's memory.
- 2026-12-28T15:20Z Run 52321650074: the image jobs stop in rouge/libhangul, whose commands call sed, which its sandbox did not have. Added sed and grep; building the five elements on the shared build machine before the next push.
- 2026-12-28T16:11Z The five elements build on the shared build machine (aarch64), after two repairs of the build side: sed and grep for two elements, and libhangul's pkg-config file, which upstream's CMake build does not write. Pushed (7f383ec49), run 52333753868.
- 2026-12-28T16:16Z The elements built here (aarch64) were run in a root filesystem made of them and freedesktop-sdk's: the files are the list's, 10,090,001 bytes plus 84 KB of license texts, and G37's typing part passes; fcitx5 holds 15 MB of memory (VmRSS). Still to come from run 52333753868: the same in the image, on x86_64.
- 2026-12-28T16:53Z Run 52333753868: both images and lints green, G37 red by the test's own faults (its guest library was not sent along, and the person could not read its script). Repaired and tried outside the image; committed, not pushed.
- 2026-12-28T16:53Z Pushed the G37 test repair (654590e5d) and started G37 alone by hand on run 52333753868's image: run 52341424275.
- 2026-12-28T17:28Z x86_64, run 52341424275: types Korean on the image, ready in 0.09 s, 18 MB, 10 MB on the disk.
  - The one red point was the test's own: it counted seven files that other parts of the image already bring. Test corrected, not yet run again on the image.
- 2026-12-28T17:39Z Not shown yet: that it types Korean on ARM. The image tests run on x86_64 only; one start of the aarch64 image is planned after the twenty-second joint branch.
- 2026-12-28T17:43Z Green on an image (52348276870): Korean is typed, the list of files is exact, ready in 0.07 s, 10 MB on the disk. It goes out with the twenty-second joint branch. ARM is built and not tried yet.
- 2026-12-28T17:46Z Lot 2, Chinese by pinyin, begins. The word list is settled by the owner's answer of 10:32Z (T1922): the one that comes with fcitx5, as a package of its own. The sizes come first.
- 2026-12-28T17:47Z reworded the goal; it was:
  - The programs that turn typed letters into Chinese and Korean are in the image, built from source and as small as the design allows.
  - The owner chose fcitx5 with its engines (D263). Kit's page says how the desktop starts it and draws what it shows: desktop/compositor/docs/proposals/input-methods.md, section 16 lists what the base builds.
  - What is needed: fcitx5 with the engines for Korean, pinyin and zhuyin, their libraries, and to build them Boost (its `iostreams` part alone), nlohmann_json and Corrosion, which freedesktop-sdk does not have. About 70 MB with what is not used left out.
  - Not before the third piece of Kit's order. The Chinese word list stays a package of its own; whether it is shipped waits for the owner.
- 2026-12-28T17:47Z Lot 2 (pinyin) started: sizes first, measured on Fedora's packages of the same versions on a hosted x86_64 machine (gh-52350984752).
- 2026-12-28T18:04Z Lot 2 sizes: pinyin with Traditional adds about 45 MB on the disk, the language model 35 of them; typing holds 61 MB of memory, 71 MB with Traditional.
  - Measured on Fedora's packages of the same versions (aarch64), cut to the files that are kept; the image's own figures come with the build.
- 2026-12-28T18:38Z Lot 2 (pinyin) is written and committed locally, not built yet: pinyin from source, the word list as an element of its own, Traditional left for later at the desktop's word.
  - The image test types nihao and zhongguo with the desktop's settings; tried on Fedora's packages of the same versions, and red without pinyin.
- 2026-12-28T18:39Z reworded item 4 of 'Done when'; it was: Korean, pinyin and zhuyin are typed in an image test, with the desktop's piece that uses it
- 2026-12-28T19:04Z Lot 2's four new parts build from source on ARM, and what was built types Korean and Chinese inside the desktop's limits: 52 MB on the disk for both, about 66 MB of memory with pinyin.
  - Not yet in an image.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:42Z Green on an image with both languages (run 52364629023): Korean and pinyin are typed, the list of 38 files is exact, about 64 MB of memory with both on x86_64.
  - The TEST image is about 37 MB larger packed; the product images are unchanged, byte for byte. Not booted on ARM. It goes out with the twenty-second joint branch.
- 2026-12-28T22:22Z Both languages are done and waiting: they land with the twenty-second joint branch, whose whole run is 52393649404.
  - Nobody works on this until then. After it: one start of the ARM image, then zhuyin.
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). Korean and Chinese by pinyin are in the development image, for the desktop to start.
- 2026-12-29T01:42Z Nobody works on this now. Next: one start of the ARM image with Korean and pinyin, then zhuyin.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T19:11Z arm64 rows begin on a Mac virtual machine, with the TEST image of base run 52568480452.
- 2026-12-29T19:55Z Typing was not tried on aarch64 tonight: the time ran out. mac-vm test G37 is added on base/arm-rows and not tried yet.
- 2026-12-29T20:47Z On aarch64 (Mac virtual machine, the TEST image of base run 52568480452): G37 passes, Korean and Chinese pinyin are typed. x86_64 passes it in the same run.
- 2026-12-29T21:00Z Coordinator: Korean and pinyin are typed on both architectures. Zhuyin is what is left of the fourth item.

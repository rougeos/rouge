---
id: T2308
title: Typing Chinese and Korean: fcitx5 and its engines in the image
status: in-progress
owner: t2308-korean
area: os
created: 2026-12-28
updated: 2026-12-28T14:33Z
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

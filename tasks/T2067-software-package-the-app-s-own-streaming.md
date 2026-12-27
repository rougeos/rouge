---
id: T2067
title: Software — Package the app’s own streaming catalog reader
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-27
updated: 2026-12-27T13:37Z
parent: T1003
---

## Goal

The owner chose an app-owned streaming reader in T1003. The native trial takes an open catalog file and sends listings back to the app. T992 found that the packaging step rejects its binary and executable mode.

Please agree the smallest package contract with OS and Apps. Try one declared, architecture-matched helper in a signed app with its licenses. Keep the launch inside the app sandbox. Apps handles cancellation, resource limits and the reader itself.

## Done when

- [ ] Give Apps and OS the supported inputs, installed location and way to find the executable. Keep other undeclared files out.
- [ ] Check a package for x86_64 and aarch64, including the executable mode and licenses. Report any obstacle before broadening scope.

## Log

- 2026-12-27T13:19Z assigned: t656-app-package
- 2026-12-27T13:19Z Split in two by the coordinator: first the contract on one page, for any app that brings one compiled helper; the build after Apps has answered the owner's questions of 2026-12-27 on T1003 (what an update of the catalog costs, whether only what changed can be read).
- 2026-12-27T13:19Z started
- 2026-12-27T13:22Z Read the packager, the declaration, the launcher, the framework's two own helpers and the base's elements as they are on main. Reading only.
  - Still so today: an unknown field of the declaration, a file outside the layout and an executable other than bin/start are each refused.
  - Asked the base's coordinator five exact questions about its half: the element, the same bytes twice, the license texts, later checks of the package, two tools of the stock platform.
- 2026-12-27T13:23Z The contract is written, one page, and with the coordinator. Nothing is built.
  - One declared helper with a name and a purpose. The base's element compiles it for each processor type, the packager copies it and refuses everything else.
  - It lies in the app's own folder and is found by one call of the framework, in a checkout too.
  - How it is started is a rule in a document, not a call: smaller, and there is one user.
  - Tried in plain Node on macOS: the start options (no shell, empty environment, the open file handed over, a cancel and a time limit that kill). Nothing ran inside a Flatpak.
  - Open: two short questions to the base's coordinator, on the license folder and on later checks of the package.
- 2026-12-27T13:23Z blocked: Waits for the coordinator's word on the contract, and for Apps' answer to the owner on T1003 before anything is built.
- 2026-12-27T13:23Z The base's coordinator answered all of it, and the page has the answers.
  - The license folder is handed over with the program, from an index of the helper's own.
  - Nothing after the packager refuses a second executable.
  - An element of this kind is already measured as identical when built twice.
- 2026-12-27T13:23Z The contract is settled between the three teams: an app declares one compiled helper with a name and a purpose, the base builds it for each processor type, the packager takes exactly that one file and refuses everything else, and the app finds it by a call of the framework.
  - It starts with no shell and an empty environment, sets its own limits of memory and time first, and ends with the app.
  - It is built when Apps has the reader's test program (T2070).
- 2026-12-27T13:23Z blocked: Apps' test program for the reader (T2070): the packager's part is built against it.
- 2026-12-27T13:24Z The coordinator settled the contract: all five points stand.
  - Added: the helper looks once whether its parent is still there, no print that can fail on a closed pipe, and the release profile of the framework's own helper.
  - Order: Apps writes the reader against the start rule (T2070), then Kit builds its part, then the base's element, then the signed check (T2069).
- 2026-12-27T13:24Z blocked: Waits for Apps' reader to run in a checkout (T2070). Then Kit's part is built.
- 2026-12-27T13:29Z unblocked
- 2026-12-27T13:29Z Apps' reader runs in a checkout, on Linux (arm64) and macOS, started by the rule. macOS refuses the memory limit, so that one is for Linux alone.
  - Kit's part is started, in the order the coordinator set: the declaration, the launcher's variable, the packager, the call.
- 2026-12-27T13:37Z Kit's part is written: branch kit/t2067-app-helper, 10e282c51.
  - An app declares one helper; the launcher names its path, in a package and in a checkout; the packager takes that one file with its licenses and refuses the rest. The page is kit/docs/app-helper.md.
  - Plain tests of the command line and of appHelper pass on macOS: 106 and 9.
  - Each check is being taken out in a copy of the tree, one at a time: red so far, each of them.
  - Apps' reader, built for Linux on arm64, is taken for aarch64 and refused for x86_64; the macOS build is refused.
  - Next: package and start it on both Linux processor types, once Apps' source is on a pushed branch.

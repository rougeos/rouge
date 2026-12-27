---
id: T2067
title: Software — Package the app’s own streaming catalog reader
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-27
updated: 2026-12-27T13:19Z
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

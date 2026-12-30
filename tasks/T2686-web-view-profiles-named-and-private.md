---
id: T2686
title: Web view: profiles, named and private
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:12Z
parent: T503
---

## Goal

A profile is one set of cookies, storage and sign-ins. The browser has several side by side, and a private one that leaves nothing on the disk (kit/docs/proposals/web-view-component.md, section 4).

Today every page of an app shares one.

## Done when

- [ ] Two profiles of one app share no cookie, storage or cache, checked with the real engine
- [ ] A private profile is in memory alone and gone with its last page; nothing of it is on the disk
- [ ] A named profile is there again after a restart, inside the app's own data
- [ ] A page opened by another has its opener's profile

## Log

- 2026-12-30T02:13Z started
- 2026-12-30T02:27Z profiles on the line, in the framework, the engine and the package; checks of kit-web with the stand-in pass on Linux arm64 (two closing tests also to be read on a workflow run). Next: checks with the real engine in a hosted job
- 2026-12-30T02:27Z docs and the entry for app authors written; hosted job gh-52662944031 runs the real engine checks on arm64
- 2026-12-30T03:01Z real engine on Linux arm64 (hosted gh-52666053534): all five pass (profiles share nothing, named after a restart, private gone and nothing on disk, opened page sees opener's; memory). Next: each fault put back, x86_64, macOS, workflow
- 2026-12-30T03:12Z real engine: all pass on Linux x86_64 (gh-52667714525) and macOS arm64 hosted (gh-52667745603, stand-in checks too). Framework faults each seen red. Engine faults running; then the kit workflow

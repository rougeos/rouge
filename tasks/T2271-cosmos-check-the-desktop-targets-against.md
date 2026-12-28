---
id: T2271
title: Cosmos — Check the desktop targets against the article and Back trial
status: done
owner: apps-cosmos-platforms
area: apps
created: 2026-12-28
updated: 2026-12-28T01:38Z
parent: T503
---

## Goal

Kit T2054 now has Mac evidence from both engine arrangements. T503 asks which systems support opening a page and using Back in the browser.

Match the linked articles and two editable views from T2253 and T2263 to the actual Kit checks on Linux, macOS and Windows. Work from sources and existing evidence. Keep Kit engine checks, supported application controls and an installed Cosmos window distinct.

## Done when

- [x] For each target, identify which public app surface works, what a real engine exercised, any gaps in prior evidence, and which branch or commit it covers.
- [x] Give a reusable route for the outstanding article and Back check with existing tools and local pages, or identify the first missing dependency. Avoid repeating work Kit is already doing.

## Log

- 2026-12-28T01:32Z started: Comparing the local evidence for the public Kit component, each engine and the installed browser across Linux, macOS and Windows.
- 2026-12-28T01:34Z All four retained article logs identify f3d466dcd and Linux arm64. T2263 measured the first draft and history being lost on remount.
  - The retained Mac log is for 3937a8ced. It measured both arrangements and recorded one set of 14 page checks. The pending 83b51ec99 changes two checks only.
- 2026-12-28T01:35Z Read the retained job headers and logs. Linux probes 52176251290 and 52176261630 were arm64 and x86_64 respectively at b7fbe6c53. Their 13 page checks exercise the Rust engine.
  - Only Linux arm64 has the four public article runs. The Mac component on main still hosts the engine in process. Windows lacks a pinned build and a Kit backend.
- 2026-12-28T01:35Z checked: For each target, identify which public app surface works, what a real engine exercised, any gaps in prior evidence, and which branch or commit it covers.
- 2026-12-28T01:37Z Prepared a private platform table with direct links to the four component logs and the two loopback documents.
  - The x86_64 comparison can reuse T2253. The Mac needs a web-enabled module with the demo because the article driver is Linux-only. T2184 has the two-draft case.
  - No installed Cosmos result on any target. No new jobs, builds or tests.
- 2026-12-28T01:37Z checked: Give a reusable route for the outstanding article and Back check with existing tools and local pages, or identify the first missing dependency. Avoid repeating work Kit is already doing.
- 2026-12-28T01:38Z Verified the four arm64 article results against the retained logs and checked the T2054 handoff for both Linux architectures and macOS. The candidate 83b51ec99 changes engine tests only. The download script pins no Windows build.
  - The T2253 branch still points at the tested commit locally. A separate x86_64 trial can use the same article pair.
- 2026-12-28T01:38Z done

## Result

Only Linux arm64 has demonstrated Back through the public WebView on these articles. Both Linux processor types and macOS have real engine checks. Windows still needs a host and a pinned engine.
No installed Cosmos window has been checked. The article trial on Linux x86_64 is next.

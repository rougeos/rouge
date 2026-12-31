---
id: T2276
title: Cosmos — Prepare the article and Back check for the isolated Mac
status: done
owner: apps-cosmos-platforms
area: apps
created: 2026-12-28
updated: 2026-12-28T01:54Z
parent: T503
---

## Goal

Adapt the T2253 articles to the actual Kit web demo for macOS. Prepare a reproducible procedure for the separate engine in T2054 on a supported isolated Mac. Keep the design previews unchanged.

## Done when

- [x] Provide the local fixture and steps for a reader to follow the link, go Back and check title, address and both directions. Verify what the demo exposes.
- [x] Check the prerequisites against Kit’s Mac runner. Identify what can run there today and what needs to land before the first macOS article trial.

## Log

- 2026-12-28T01:49Z started: Reviewing the Mac demo and hosted runner for an isolated two-article check. This preparation uses local source only.
- 2026-12-28T01:50Z The demo uses one fixed starting address for its main view. The unfocused field reads the current URL, the title sits under it and each arrow dims from its own history flag.
  - The hosted Mac command prepares Rust only. The regular Mac check builds Kit without the optional web feature. Neither supplies a ready demo.
- 2026-12-28T01:52Z The two HTML files match T2253 byte for byte. After normalizing just the port the three expected states from Linux arm64 match x86_64.
  - Prepared an optional patch to record the main view callbacks, omit the otherwise mounted blank view and reject external defaults. Static patch and syntax checks only. No demo or server ran.
- 2026-12-28T01:52Z checked: Check the prerequisites against Kit’s Mac runner. Identify what can run there today and what needs to land before the first macOS article trial.
- 2026-12-28T01:53Z checked: Provide the local fixture and steps for a reader to follow the link, go Back and check title, address and both directions. Verify what the demo exposes.
- 2026-12-28T01:53Z Prepared the reader procedure and loopback fixture for review. The stock demo keeps a second view mounted even with a blank address. The optional single-view trace retains the real link and Back action.
  - Kit needs to supply a matched demo bundle, launcher, web-enabled module and separate Mac engine with its pinned framework from T2054 or its reviewed successor. The Mac component result remains open.
- 2026-12-28T01:54Z I compared all three expected states with both Linux logs. The demo source matches the separate-engine branch at 1c65782bf, and the recording patch applies. Asked Kit for the supported launcher and matching web-enabled builds. No Mac demo was started.
- 2026-12-28T01:54Z done

## Result

The two articles and a recording procedure are prepared for the Mac demo. Source checks passed. The actual link and Back trial remains open under T503.

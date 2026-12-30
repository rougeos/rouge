---
id: T2799
title: Web view — Let Cosmos receive or cancel a download when a tab closes
status: in-progress
owner: apps-t2799
area: kit
created: 2026-12-30
updated: 2026-12-30T17:30Z
parent: T503
---

## Goal

In Cosmos, open a local page that starts a download, opens a second tab and closes itself. The new tab should still open. The download belongs to the profile that started it.

T2097 checked both event orders with a model. The current web view gives Cosmos no download to accept or cancel. Test the live engine with a small file and a destination the app may already write. Deciding where a person saves files is separate. No new folder access is requested.

## Done when

- [ ] Give Cosmos a way to accept or cancel the download and observe its result through the public Kit interface. Keep the current refusal when no handler takes it.
- [ ] Repeat T2097 with a live local page. Check the file contents, cancellation, the surviving tab and the originating profile on both Linux architectures.

## Log

- 2026-12-30T17:16Z started: Apps is carrying this for Kit on kit/t2799-web-download. Trace the originating profile and the tab lifetime. Verify acceptance, default refusal and cancellation with real local pages on both processors. Kit reviews and lands.
- 2026-12-30T17:18Z The engine line already checks a download’s name and number. The live engine sends no download and the JavaScript bridge discards it. A page awaiting acceptance also refuses every child tab.
  - I will test both event orders with a loopback server, a file in a disposable folder and the profile that opened the page. The download needs its own lifetime when a view closes.
- 2026-12-30T17:23Z The first signed commit, 678677745f, connects Chromium’s download callbacks to the app and buffers offers while a tab is awaiting acceptance. Hosted compile and checks started in 52801772779.
- 2026-12-30T17:26Z 9d351cee34 adds onDownload, save, cancel and result. The app must supply an absolute path. A temporary sibling file is linked into place only on success, preserving any existing destination.
  - The engine checks the app greeting before it can offer downloads. The 29 existing JS checks and a focused type check passed. Live arm64 trial 52802257078 has started.
- 2026-12-30T17:27Z 33 JS checks pass, including both held event orders and refusing a missing, late or throwing handler. Trial 52801772779 passed engine clippy. With the web feature, clippy flagged the existing host callback signature. I will reuse its Wake type.
- 2026-12-30T17:28Z f93407eb2e adds in-process checks for both orders, a refused parent, the last page closing, duplicate results and reuse of an engine’s own download number after restart. Hosted job 52802577719 runs them.
- 2026-12-30T17:30Z The API guide now documents refusal, cancellation and which profile owns the transfer. The first live trial has been running for four minutes while I review the lifecycle and cleanup paths.

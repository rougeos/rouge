---
id: T2799
title: Web view — Let Cosmos receive or cancel a download when a tab closes
status: done
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T503
---

## Goal

In Cosmos, open a local page that starts a download, opens a second tab and closes itself. The new tab should still open. The download belongs to the profile that started it.

T2097 checked both event orders with a model. The current web view gives Cosmos no download to accept or cancel. Test the live engine with a small file and a destination the app may already write. Deciding where a person saves files is separate. No new folder access is requested.

## Done when

- [x] Give Cosmos a way to accept or cancel the download and observe its result through the public Kit interface. Keep the current refusal when no handler takes it.
- [x] Repeat T2097 with a live local page. Check the file contents, cancellation, the surviving tab and the originating profile on both Linux architectures.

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
- 2026-12-30T17:33Z Hosted arm64 run 52802577719 passed 99 Rust tests and 33 JavaScript checks. The engine, web crate and web-enabled Node host passed clippy. Review found that canceling a save without any tabs open must also check the engine is answering. I have added that check.
- 2026-12-30T17:36Z Live ARM64 52802257078 passed all six local-page cases on 9d351cee34. Both event orders kept Personal and the expected bytes while the app selected Studio.\n9d4ac19858 requests a heartbeat on cancellation after all tabs close, with a regression and stricter live checks for interrupted streams. Hosted x86_64 checks started in 52803808028.
- 2026-12-30T17:38Z Signed d4adac2b2e adds a complete small response before the page is accepted. A focused syntax check and 34 JavaScript tests passed.
  - The full Kit run has started, with x86_64 alongside ARM64. Hosted engine trials 52804267560 and 52804283413 check both architectures on this head.
- 2026-12-30T17:38Z Hosted x86_64 trial 52803808028 passed all three Rust download tests, including the heartbeat check, the web crate and engine clippy checks, and all 34 JavaScript tests.
- 2026-12-30T17:38Z checked: Give Cosmos a way to accept or cancel the download and observe its result through the public Kit interface. Keep the current refusal when no handler takes it.
- 2026-12-30T17:38Z blocked: Waiting for the two hosted live-engine jobs and the full Kit run to finish on d4adac2b2e.
- 2026-12-30T17:45Z unblocked: Both live engine runs passed all seven cases on d4adac2b2e, ARM64 52804267560 and x86_64 52804283413.
- 2026-12-30T17:45Z Both event orders delivered after the offer handler returned and before one close. With Studio selected, the surviving tab and file contents both confirmed Personal.
  - The loopback server observed disconnection on cancellation, refusal and no handler. The pre-existing destination stayed intact and even the file sent in full before acceptance saved correctly.
- 2026-12-30T17:45Z checked: Repeat T2097 with a live local page. Check the file contents, cancellation, the surviving tab and the originating profile on both Linux architectures.
- 2026-12-30T17:45Z blocked: The full Kit workflow 52804257907 is still running. Its engine checks passed on both architectures.
- 2026-12-30T17:48Z Apps checked mixed releases against cd39083c5e in arm64 run 52804671327. With d4adac2b2e throughout, one download was offered and canceled. All four mixed combinations refused, left no file and loaded the next page.
- 2026-12-30T17:54Z Apps checked T2796 with this branch on x86_64 52805150583 and ARM64 52805154925. Cancel settled in about 30 seconds with no tabs left and the engine paused. A fresh engine then saved to the same path.
  - The control and four mixed-version combinations also passed between the previous desktop and this branch on ARM64 52804671327.
- 2026-12-30T17:59Z A trial joining the web sources for desktop 82 passed on arm64 (52806303092) and x86_64 (52806312812) with the T2732 field correction. The 127 enabled tests included the three download regressions. The live trial covered refusal and page recovery. Repeat live downloads on the integrated branch.
- 2026-12-30T18:00Z The desktop 82 recovery trial needed the documented development settings for a runner without user namespaces. The live download test replaces those settings before opening its first page. I will compare the existing test with a version that preserves the runner settings, using only the loopback server and a disposable build of the combined sources. No product or branch change.
- 2026-12-30T18:01Z Arm64 52808370152 and x86_64 52808372541 are building the combined desktop 82 engine and native module. I checked the Rust sources, Cargo inputs and web package against the temporary merge before dispatch. Only the download test changes between attempts. Check by 18:24 UTC.
- 2026-12-30T18:07Z unblocked: Full Kit workflow 52804257907 passed on d4adac2b2e, including both Linux architectures, the macOS build and the judged job. No unjudged check was reported.
- 2026-12-30T18:07Z Handed the signed branch kit/t2799-web-download to Apps for Kit review and landing in desktop 82.
  - The app must already have access to the destination and the file system must support hard links. This change adds no picker, permission, or app interface.
- 2026-12-30T18:07Z assigned: apps-coordinator
- 2026-12-30T18:07Z Correction to the earlier workflow summary. The status option for unjudged checks reads the compositor only. I read the final Kit report for 52804257907. All 42 scheduled jobs passed, with six unrelated cases per processor lacking a verdict. T2668 covers the external disk and T2800 covers GTK drag and four launch checks.
  - On each Linux processor, all three Rust download checks and 69 web cases in behavior group 6 passed. Apps verified the signed head and clean trial merges with main and the desktop 82 branch.
- 2026-12-30T18:07Z blocked: Kit to review and land kit/t2799-web-download at d4adac2b2e in desktop 82. Apps is checking the test settings for the combined sources on both Linux processors in 52808370152 and 52808372541, due by 18:24 UTC.
- 2026-12-30T18:13Z Arm64 run 52808370152 reproduced the problem on the combined web sources. The original test lost the runner settings and stopped before its first local page. With only the test changed to retain those settings, all seven cases passed on the same engine and native module. The package and its isolation rules were unchanged.
- 2026-12-30T18:14Z The same comparison passed on x86_64 in 52808372541. On each processor the original test stopped waiting for Studio. The test that retained the runner settings passed all seven cases on the combined desktop 82 sources.
  - I checked that the test patch applies to d4adac2b2e and passes the Node syntax check. Kit has the patch for integration with T2732. No signed branch, app permissions or packaged settings changed.
- 2026-12-30T18:14Z blocked: Kit to review and land kit/t2799-web-download at d4adac2b2e in desktop 82. When joining T2732, keep the runner settings in the live download test. Both Linux trials passed with that adjustment.
- 2026-12-30T18:54Z blocked: Kit joined d4adac2b2e in desktop 82 at 915b36763f. The test at 7748660cf8 exactly matches the one that passed seven cases per processor. Waiting for the full build checks and landing.
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T21:19Z The final desktop 82 revision e145773f87 has the exact download test from 7748660cf8. T503 is running its seven cases on both processors plus cancellation while the engine is paused after the last tab closes. Reuse the destination to verify a complete second download.
- 2026-12-30T21:37Z All seven live download cases passed on e145773f87 in arm64 run 52842158139 and x86_64 run 52842166639. With the last tab closed and its engine suspended, Cancel returned after 30.09 s and 30.08 s respectively. Neither left a partial file. One new engine saved all 262,148 bytes at that same path.
- 2026-12-30T21:37Z blocked: The joined desktop 82 branch passed the live download and cancellation checks on both processors. Waiting for Kit’s full checks and landing.
- 2026-12-30T23:24Z unblocked
- 2026-12-30T23:24Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.

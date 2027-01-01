---
id: T2686
title: Web view: profiles, named and private
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T13:04Z
parent: T503
---

## Goal

A profile is one set of cookies, storage and sign-ins. The browser has several side by side, and a private one that leaves nothing on the disk (kit/docs/proposals/web-view-component.md, section 4).

Today every page of an app shares one.

## Done when

- [x] Two profiles of one app share no cookie, storage or cache, checked with the real engine
- [x] A private profile is in memory alone and gone with its last page; nothing of it is on the disk
- [x] A named profile is there again after a restart, inside the app's own data
- [x] A page opened by another has its opener's profile

## Log

- 2026-12-30T02:13Z started
- 2026-12-30T02:27Z profiles on the line, in the framework, the engine and the package; checks of kit-web with the stand-in pass on Linux arm64 (two closing tests also to be read on a workflow run). Next: checks with the real engine in a hosted job
- 2026-12-30T02:27Z docs and the entry for app authors written; hosted job gh-52662944031 runs the real engine checks on arm64
- 2026-12-30T03:01Z real engine on Linux arm64 (hosted gh-52666053534): all five pass (profiles share nothing, named after a restart, private gone and nothing on disk, opened page sees opener's; memory). Next: each fault put back, x86_64, macOS, workflow
- 2026-12-30T03:12Z real engine: all pass on Linux x86_64 (gh-52667714525) and macOS arm64 hosted (gh-52667745603, stand-in checks too). Framework faults each seen red. Engine faults running; then the kit workflow
- 2026-12-30T03:34Z engine faults each seen red (gh-52669015269, gh-52670408824). First workflow run 52669037740 failed in unit-rust on fs-volumes.disk.never-whole, repaired on joint-78: merged it, full run 52672046571 started
- 2026-12-30T03:49Z checked: Two profiles of one app share no cookie, storage or cache, checked with the real engine
- 2026-12-30T03:49Z checked: A private profile is in memory alone and gone with its last page; nothing of it is on the disk
- 2026-12-30T03:49Z checked: A named profile is there again after a restart, inside the app's own data
- 2026-12-30T03:49Z checked: A page opened by another has its opener's profile
- 2026-12-30T03:49Z web-view part: profiles checks pass with the stand-in and each fault put back is seen red (gh-52673103734). Waiting for run 52672123847
- 2026-12-30T04:16Z handed off: head 11ea627695, run 52672123847 arm64 green, x86_64 still running
- 2026-12-30T04:53Z The four pieces of the web view (T2342, T2685, T2686, T2692) are being joined into one branch, kit/engine-line, on top of the 79th build. They are checked and landed together.
- 2026-12-30T04:53Z Run 52672123847 read job by job: 40 jobs on arm64, x86_64 and macOS, no failure.
- 2026-12-30T06:22Z Joined with the other three web view pieces on kit/engine-line (a797838ef0). The real-engine checks of all four passed on hosted arm64 and x86_64. The branch is not landed.
  - One strokes check failed on x86_64 in the branch's own run; a fix to the check (4fb0ef731b) is being rerun.
- 2026-12-30T07:32Z One check of the real engine was red once on arm64 at the newest state: the first press on a page had no effect. The other checks passed, and this one had passed twice on both processors before. Build 80 waits until the cause is known.
- 2026-12-30T09:10Z Taking the press check over: one red on arm64, cause not known yet. Read the old jobs: the two later 'green' ones ran the check against the unrepaired engine files, on purpose. Starting hosted trace jobs that log each step of a press, with and without load.
- 2026-12-30T09:26Z Reproduced: without the 500 ms wait, about 1 press in 8 to 1 in 3 is lost on hosted arm64. The press leaves our view, the engine hands it to Chromium, the page never sees it; every lost one came before the page's first paint. Next: what the view showed at that moment, and whether waiting for a picture of the page itself ends the losses.
- 2026-12-30T09:52Z Cause found: the press is dropped by Chromium before the page's first paint; the view then showed a blank picture, which the check took for the page. Waiting for a grey picture of the page: 0 lost in 1421 presses, against 150 lost in 1424 the old way. The check now waits for the page to say it has painted; running old and new side by side on hosted arm64.
- 2026-12-30T10:08Z On main with the 80th build of the desktop (2ccd649152). The full runs were green on both processors.
- 2026-12-30T10:16Z The press check's red is the check's fault: it pressed before the page had painted. Fixed on kit/engine-line: the two press checks wait for the page to say it has painted, and the 500 ms waits are gone. Hosted arm64, three loads: old check with no wait red 23 of 149 times, new one 0 of 149, link check 0 of 149, whole profiles file 7 of 7 in each job. Not run on x86_64 or macOS since the change.
- 2026-12-30T10:17Z Read by the coordinator: right, and in Build 81 (7e28caa32e). A press before a page's first paint is dropped inside Chromium. The view is still blank then, so nobody has anything to press; only the check was wrong. It now waits for the page's own word that it has painted.
  - Before and after, side by side on arm64: 23 of 149 red, 0 of 149. Its x86_64 run comes with Build 81's.
- 2026-12-31T13:04Z On main at image 36 the check of web profiles failed once, on x86_64 only: the private profile read as "0". No profile was wrong. The stand-in's page has that title for a moment while it loads, and the check took the first title it saw. It now waits for the page's own title, for ten seconds, and still fails if that never comes. In build 86; its next whole run shows it.

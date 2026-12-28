---
id: T2248
title: Cosmos — Exercise the offline feature shortlist in a browser
status: done
owner: apps-cosmos-browser
area: apps
created: 2026-12-27
updated: 2026-12-27T23:52Z
parent: T2064
---

## Goal

T2235 tested the offline worksheet using generated controls. Try the packaged HTML in a real isolated browser with generated preferences. Keep all answers private, leave the existing archive untouched and use no outside sites.

## Done when

- [x] Check for a suitable prebuilt headless browser inside an approved Linux build machine. Keep a fresh temporary profile below the project build folder with no external requests. Exercise the actual review and local illustrations, then a deliberate draft download and reload if supported. No desktop, clipboard or input on the owner’s Mac.
- [x] Check that a partial answer and undecided choices survive. Exercise a replacement that is declined. Account for what is browser behavior and what remains simulated. If no suitable engine is available, record that blocker and prepare an offline browser check for a later run.

## Log

- 2026-12-27T23:43Z started
- 2026-12-27T23:44Z I found an installed Linux Chromium headless shell and a working private network namespace with only loopback and no routes. I will use local files in a disposable profile and exchange browser commands through pipes.
- 2026-12-27T23:45Z The packaged worksheet opened in Chromium with a disposable profile, no display and networking disabled. The browser saw 48 feature rows, 19 image elements, a blank reply and zero external requests. Next I will check decoding and deliberate draft handling.
- 2026-12-27T23:47Z The first image count covered only the four layouts and nine Favorite examples. I found the six remaining pictures inside two folded sections and am adding checks that open both sections in each theme.
- 2026-12-27T23:48Z Both themes passed. The two illustrated areas contain four expandable panels in all. Opening them brought the total to 19 decoded pictures per theme. The local study opened with 41 references. Chromium downloaded the chosen draft and a new process restored it with 45 undecided fields. Declining a replacement kept the edits and left the downloaded bytes intact.
- 2026-12-27T23:48Z checked: Check for a suitable prebuilt headless browser inside an approved Linux build machine. Keep a fresh temporary profile below the project build folder with no external requests. Exercise the actual review and local illustrations, then a deliberate draft download and reload if supported. No desktop, clipboard or input on the owner’s Mac.
- 2026-12-27T23:48Z checked: Check that a partial answer and undecided choices survive. Exercise a replacement that is declined. Account for what is browser behavior and what remains simulated. If no suitable engine is available, record that blocker and prepare an offline browser check for a later run.
- 2026-12-27T23:49Z The repeat passed with two 1280 × 900 captures before selecting answers. Chromium executed the page, download, file reading and confirmation. Automation drove the controls, supplied the downloaded file to the intercepted chooser and declined the page confirmation. No native picker, clipboard or desktop interaction was tested. The archive digest matched and temporary data was removed.
- 2026-12-27T23:50Z I ran the published archive in two isolated Chromium processes and reviewed the light opening and dark One item screens. All 38 images loaded. Neither process attempted an outside request.
  - The actual download preserved six choices and 45 open fields. Declining replacement kept the new edit and the original file. Automation supplied the file. Native picker and clipboard behavior remain unchecked.
- 2026-12-27T23:52Z done

## Result

In isolated Chromium all 38 local images loaded without an outside request. The downloaded draft restored six choices and 45 undecided fields in a blank profile. Declining replacement kept the edit and the original file. Native dialogs and clipboard remain unchecked.

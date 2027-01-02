---
id: T3150
title: Preview: the same picture opens in windows of two sizes
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T08:27Z
parent: T103
---

## Goal

A picture opened from Files should have a window that fits it, the same each time.

On image 43 (x86_64, virtual machine) a picture of 300 × 200 was opened six times, with Preview quit or closed between:

- 920 × 620, three times, once of them after Preview had been opened empty
- 500 × 320, three times

Steps: double-click the picture in Files, Control-Q, and again (run 53217390252; seen before in 53215727520).

From reading the source, not shown yet: 500 × 320 is the size that fits the picture, and 920 × 620 is taken when the picture's size is known only after the window has opened. To look at first: `isWaitingForSize` and `initialContentSize` in `apps/preview/src/preview.tsx`.

## Done when

- [x] The same picture opens in a window of the same size every time, from Files, after Quit and after Preview was opened empty
- [x] A check opens one picture several times and compares the sizes; it fails without the repair
- [x] Seen on an installed image

## Log

- 2027-01-01T23:58Z Read in the framework: a new window waits for its content 150 ms at most from its first render, then opens at the default size and keeps it (`isLoading` in kit/packages/react/src/window.tsx). It says so on standard error: “initialContentSize … came after the window was shown and was not used”. A slow start would explain the two sizes; to be shown with that line in the journal.
- 2027-01-01T23:58Z started
- 2027-01-02T01:22Z Taken over from an agent that hung; branch brought to origin/main. Repair written and pushed: Preview reads a JPEG's or PNG's upright size from the file's first bytes (apps/preview/src/pictureSize.ts), before the helper starts. Unit tests 52, 50 pass and 2 skipped on macOS; the new one fails without the change. Next: the cause and the sizes measured on hosted runners
- 2027-01-02T01:24Z Window check added (apps/preview/test/window.py, behaviour part preview-window); pushed 1f20c172b4. Measurement with the real picture helper started on hosted runners, before and after: runs 53229093096 (x86_64) and 53229095950 (arm64)
- 2027-01-02T01:49Z First hosted measurement (arm64 run 53230389937): without the repair 920x620 in all starts, with it one size per picture at rest and under 12 busy loops; the size from the file is in hand 35 ms at most after the first commit. The real helper could not make its sandbox there (cannotConfine), so the helper's own times are not yet measured; running again on both architectures with the runner's user namespaces open
- 2027-01-02T02:04Z Both architectures measured with the real helper (runs 53231758724 arm64, 53231756303 x86_64). Under 12 busy loops the picture helper's facts arrive 46 to 204 ms after the first commit, the size from the file 4 to 49 ms. Pictures had one size in all; a PDF (not changed by the repair) opened at 920x620 in 3 of 40 loaded x86_64 starts. Orientations 1 to 8 read from the file equal the helper's. Running once more under heavier load, to show the late line for a picture
- 2027-01-02T02:05Z Merged origin/main (no conflict); types clean, Preview tests 52: 50 pass, 2 skipped (macOS). Pushed 50f70fbfe5, which starts the branch's kit run
- 2027-01-02T02:19Z Cause shown, both architectures (runs 53233406445 x86_64, 53233408279 arm64; 32 busy loops on 4 processors). Without the repair: every loaded start of a 300x200 PNG, a turned PNG and a PDF opened 920x620 with 'initialContentSize ... came after the window was shown'; the helper's facts came 180 to 370 ms after the first commit. With it: pictures one size in all; the size from the file is in hand 20 to 60 ms after the first commit. A PDF is unchanged: 920x620 in 10 of 10 loaded starts, and only a late size taken by the window (Kit's) or a wait for the facts would repair it
- 2027-01-02T02:19Z Kit run 53233626128 on 50f70fbfe5: unit-first red on one plan test of ours (the new behaviour part was not in kit/tests/ci/apps-readers). Fixed locally; waiting for the rest of the run before pushing
- 2027-01-02T02:45Z In desktop 97 (29c366bd2c on kit/apps-97; Kit’s whole run is 53237510002). Pictures only: a PDF can still open at the standard size on a very busy computer, and a proposal for that goes to Kit.
- 2027-01-02T02:50Z Kit run 53233626128 ended: arm64 all green but one FAIL, the missing apps-readers line (fixed in Kit's join, kit/apps-97 29c366bd2c); behaviour-9 passed the window check, no other FAIL in any job's log; x86_64 jobs did not run. Nothing more to push from this branch. Left: PDF (a proposal for Kit is in the report) and the sight on an installed image
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
- 2027-01-02T07:23Z Installed image 46 and 47 (full run 53247924097, x86_64 VM, real keys): a 300 by 200 picture opened from Files 6 times, after Quit, after Close Window and after Preview was opened empty, was 500 by 320 every time. Light only; one picture, no load on the machine, no PDF (gh-53263596404). arm64 not seen.
- 2027-01-02T08:27Z checked: The same picture opens in a window of the same size every time, from Files, after Quit and after Preview was opened empty
- 2027-01-02T08:27Z checked: A check opens one picture several times and compares the sizes; it fails without the repair
- 2027-01-02T08:27Z checked: Seen on an installed image
- 2027-01-02T08:27Z done

## Result

Done. The same picture opened at 500 by 320 in six of six opens on installed images 46 and 47 (x86_64 virtual machine). A test fails without the repair. Not covered: PDFs, which are a proposal for Kit, and an arm64 image.

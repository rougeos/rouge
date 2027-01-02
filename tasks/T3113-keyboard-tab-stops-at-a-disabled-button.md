---
id: T3113
title: Keyboard: Tab stops at a disabled button that took the place of a pressed one
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:22Z
parent: T3089
---

## Goal

In Setup, each panel has a Continue button at the same place. Where the next panel's Continue is disabled at first, Tab can still stop at it, with no ring drawn. Nothing shows where the keyboard is.

Seen in 3 of 60 repeats under load and in none of 20 without (hosted run 53197228618). The button was disabled the whole time. It is older than desktop 94, whose run is the first that walks Setup with the keyboard each time.

Likely cause, to be proved: the rule that a button which turns disabled keeps the keyboard (T1886) takes the new panel's button for the old one, as both have the same id.

## Done when

- [x] A disabled control is no Tab stop, also as it takes the place of one that had the keyboard under the same id
- [x] The control that had the keyboard and turns disabled itself keeps it, as settled in T1886
- [x] A check that is red before, on both processors, and the setup's walk green in 60 repeats under load

## Log

- 2027-01-01T20:56Z started
- 2027-01-01T20:56Z Taken from T3089. Proving the cause in keeps_keyboard on a hosted runner with a check that forces the order (press, new page with a switched-off button of the same testID, a second change before a frame) and a log line in the backend.
- 2027-01-01T21:14Z Cause proved on a hosted runner with a log line in the backend (gh-53198502442, 6 of 60 odd under load). The batch that swaps the panels drops the old Continue from focus, as it should. A second batch then comes before the renderer has drawn: it still says setup-next, and the framework finds the new panel's disabled Continue by that id and keeps the keyboard on it. Writing the check and the repair.
- 2027-01-01T21:24Z Repair pushed (51a150e1a2): what takes the removed control's key is not taken to have had the keyboard, until the next frame is drawn. A test in the backend sends the two batches with no frame between, so it needs no load. Running: that test with and without the repair, and the setup's walk 60 times under load on both processors.
- 2027-01-01T21:57Z Green on 85c88df868: the two new backend tests (the first is red with the repair taken out, without any load), all 196 backend tests, the kept-focus and focus checks (121 lines), and the setup's walk case 60 times under load plus 20 without on arm64 and x86_64 (gh-53201894028, gh-53201905824). Clippy is running.
- 2027-01-01T22:04Z Clippy is clean (gh-53205694235). Ready for review and joining into 95: kit/t3089-late-zones at 85c88df868. Not run: a whole kit run, and nothing on macOS.
- 2027-01-01T22:04Z checked: A disabled control is no Tab stop, also as it takes the place of one that had the keyboard under the same id
- 2027-01-01T22:04Z checked: The control that had the keyboard and turns disabled itself keeps it, as settled in T1886
- 2027-01-01T22:16Z checked: A check that is red before, on both processors, and the setup's walk green in 60 repeats under load
- 2027-01-01T22:16Z x86_64 too: the new test is red with the repair taken out and green with it (gh-53207436800). All three done-when items are shown. Waiting for review.
- 2027-01-01T23:22Z done

## Result

On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947)

---
id: T1229
title: Files — Keep the same window identity from the first frame through restore
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:50Z
parent: T1113
---

## Goal

Kit’s revised proposal in T426 takes the window ID from the first picture. In T1214 the first visible frame has no ID until the saved row arrives. Compare the real Files paths with the accepted proposal in 63ba445ed before the platform work starts.

Check a fresh visible start, explicit Open, background activation, a failed first visit, reopening after Close and a named restore. Only the specified windows may return. Keep the proposal separate from the current public API.

## Done when

- [x] Exercise the actual mounted browser in a bounded scratch trial. Record the identity seen at each commit and what reaches the database. Include rejection and a stale or absent restore key. Keep keys and paths out of reports.
- [x] Test a minimal candidate for stable first-frame identity if a gap exists. Check for abandoned rows, preserve deliberate close and refused launches, and send the evidence to Kit before changing production code.

## Log

- 2026-12-24T04:42Z started
- 2026-12-24T04:43Z Kit confirmed that only step 2 of T426 will fix identity at the first frame. The current and next shared builds still accept a later ID. Check preallocating a key before the first render without saving anything on a refusal. A real restore would name the rows before rendering.
- 2026-12-24T04:44Z Compared the proposal with the application entrypoint on b9d9fdca1. Files starts with a generated browser database and no supplied key on its normal visible path. A supplied restore key is exercised only via startFiles in tests today.
  - Kit currently updates the claim as the id changes. The T426 first-picture rule will be measured separately from those current answers, using the mounted JS renderer and a recording host.
- 2026-12-24T04:46Z First mounted check, using the real Files component and Kit JS reconciler with a recording host and generated SQLite data. A visible start emitted a window without an id and no row. Activation gave that same root its saved id on the next commit. Reserving a random id before render kept the first and second ids equal and still wrote nothing before acceptance.
- 2026-12-24T04:48Z Verified 22 matched cases on original and scratch JS, with two SQLite connections. Visible Activate and first Open lacked an id at the first commit. The background unit already named the first window. Direct starts and the desktop entry fallback are visible routes.
  - The reserved candidate kept one id per mounted root. Missing folders, denied first insert, cancellation and close did not leave abandoned rows. The supplied-key override needed another root to avoid renaming the first.
  - A direct unchecked stale key briefly named an empty frame. Guarding that path prevented the stale name. The proposed restore list should be filtered before rendering, so an empty match draws no browser at all. Current Kit has no restore list launch.
- 2026-12-24T04:48Z checked: Exercise the actual mounted browser in a bounded scratch trial. Record the identity seen at each commit and what reaches the database. Include rejection and a stale or absent restore key. Keep keys and paths out of reports.
- 2026-12-24T04:49Z Sent the replay and checksums to Apps for the Kit handoff. Of the 18 cases ending with a live browser, nine original roots lacked the final id on the first commit. All 18 matched with reservation.
  - This compares the actual JS host batches with the proposal. No native windows or compositor were used. Production code stays unchanged until Kit coordinates step 2.
- 2026-12-24T04:49Z blocked: Waiting for Apps review and handoff to Kit for T426 step 2.
- 2026-12-24T04:50Z Replayed all 22 pairs and checked the generated patch and database results. Of 18 final browsers, nine initially lacked the eventual ID. All 18 matched in the scratch trial. A supplied-key override used another window root, preserving the saved row. An unknown key never named a visible frame in the guarded version.
  - Sent Kit the evidence and agreed timing. No production change for this or the next shared build. Multiple simultaneous windows need a separate check.
- 2026-12-24T04:50Z checked: Test a minimal candidate for stable first-frame identity if a gap exists. Check for abandoned rows, preserve deliberate close and refused launches, and send the evidence to Kit before changing production code.
- 2026-12-24T04:50Z done

## Result

Visible starts can reserve a window ID before writing any state. The windowless service already names the first browser correctly. All 22 pairs passed and no refusal left a new row. Kit has the findings for T426 step 2.

This used the mounted app with a recording host and generated SQLite databases. Filtering a proposed restore list was simulated. The native restart protocol is still pending.

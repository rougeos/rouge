---
id: T2094
title: Cosmos — Keep a new tab with the profile that opened it
status: done
owner: apps-cosmos-pages
area: apps
created: 2026-12-27
updated: 2026-12-27T14:51Z
parent: T503
---

## Goal

An article in Personal opens a second page. Before it arrives, someone swipes to Studio or closes the original tab. Keep the new page with Personal and give its first visit to its own tab.

Apply the T2086 offer interface to the T2084 model with generated events. No changes to the design round or the Favorite options. Record what still needs a real browser.

## Done when

- [x] Exercise a visit, download and nested new page delivered immediately upon acceptance. Cover an opener that has closed and a child already gone. No tab in the newly selected profile receives these events.
- [x] Decline a popup, test an unanswered offer and account for each page release. Supply a replay and identify any remaining gaps in the interface.

## Log

- 2026-12-27T14:47Z started: Replaying the T2086 offer contract over T2084’s generated two-profile model. Checking how synchronous child callbacks and late offers behave across a switch and a close.
- 2026-12-27T14:48Z T2086 keeps an outstanding offer valid after the opener closes. This changes the late child case in the T2084 simulation.
  - The replay will reserve a fresh tab before calling accept and check that a replacement in the old slot cannot inherit a visit or a download.
- 2026-12-27T14:50Z The simulation passed. Personal received its first visit, a generated download and a nested offer inside accept while Studio kept only its original visit. A second offer remained valid after the opener closed and its slot was reused.
  - The trial cancelled both generated download requests and a stale request. It sent no traffic and saved no files from the simulated pages.
- 2026-12-27T14:50Z checked: Exercise a visit, download and nested new page delivered immediately upon acceptance. Cover an opener that has closed and a child already gone. No tab in the newly selected profile receives these events.
- 2026-12-27T14:50Z My two runs matched. All thirteen simulated pages were released once. The replay detected all four faults, including switching by the selected profile and dropping the first visit.
  - Asked Kit to clarify how to recognize an already closed page before showing a tab and what becomes of events held before it closed. The model assumes it can inspect the lifetime directly. It tests that case with no pending events.
- 2026-12-27T14:51Z Run python3 -B build/t2094/run.py and compare with build/t2094/trace.txt. The simulation released all 13 pages once. Nine were closed by tabs, three by Kit after a popup decline, no answer or no handler, and one by the engine before delivery.
  - Two runs matched. Four deliberately broken variants caught wrong-profile adoption, a lost first visit, stale slot reuse and double release.
  - Kit needs to clarify how a controller can read closed state outside a view, who releases that handle and what happens to buffered events. Delivering them before returning closed produced one visit and one download callback. Discarding them produced neither.
  - The comparison and assumptions are in build/t2094/notes.md. Live buffering, profile isolation, native releases and downloads remain unverified.
- 2026-12-27T14:51Z checked: Decline a popup, test an unanswered offer and account for each page release. Supply a replay and identify any remaining gaps in the interface.
- 2026-12-27T14:51Z done

## Result

A link opened in Personal kept its first visit, download and nested tab there while Studio was selected. Closing the first tab and reusing its place left the pending offer with Personal. Each of thirteen simulated pages closed once.

The final replay matched the saved trace and detected all four injected faults. T503 keeps the remaining checks for a child already closed, the real engine and actual profile isolation.

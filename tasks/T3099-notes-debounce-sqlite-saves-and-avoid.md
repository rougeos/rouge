---
id: T3099
title: Notes: debounce SQLite saves and avoid per-keystroke re-renders for body edits
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T02:25Z
---

## Goal

Debounce SQLite saves in Notes (and document the pattern for text-heavy apps) for body edits that do not change other parts of the UI, avoiding a SQLite UPDATE and live-query re-render on every keystroke.

Owner (2027-01-01): "Also, one thing to check: for apps like notes, for content that doesn't need to update other parts of the UI (like a note's body past the first two lines), we should debounce saves so that we don't update SQLite + rerender on every key stroke."

Confirmed in apps/notes/src/useNotes.ts (lines 396-401, 204-212, 265-281):
- Every keystroke calls change -> save() -> synchronous UPDATE notes SET document = ?, revision = revision + 1 ... invalidating ["notes"], which re-runs BOTH the full sidebar notes list live query and the SELECTED live query and re-renders the Notes view on every single character typed.
- keepPlace() also writes synchronously to SQLite on every selection/scroll change.

Design & implementation requirements:
- Keep the in-progress body edit in memory and debounce SQLite writes (e.g. ~300-500 ms idle with a bounded max-wait) whenever the edit only touches body content past the title/excerpt (first two lines / EXCERPT_LENGTH) — while still updating the sidebar immediately (or on a short cadence) when the title or visible excerpt actually changes.
- Debounce keepPlace() writes similarly so cursor/scroll movement doesn't hammer SQLite on every event.
- Flush pending debounced edits synchronously and reliably on note switch (select), new note (create), search/filter if needed, window blur/hide, and app close/Quit (onClosing / trackDrafts), preserving all existing conflict detection, Retry, and zero-data-loss guarantees (D501).
- Ensure body-only saves do not force unnecessary sidebar list re-renders when title + excerpt did not change.
- Measure keystroke frame time / SQLite write count before vs after on a large note + populated library, and generalize the debounced-editor-save guideline in specs/10-reactive-data.md / kit/docs/app-structure.md (with kit-coordinator) for future text/composer apps.

## Done when

- [x] Notes debounces SQLite writes for body edits past the title/excerpt (and for keepPlace), avoiding per-keystroke SQLite writes and unnecessary sidebar list re-renders while keeping title/excerpt updates responsive
- [x] Pending debounced saves flush cleanly on note switch, create, blur, and Quit/onClosing with existing conflict detection, Retry, and unfinished-work guarantees intact (covered by automated tests)
- [x] Keystroke SQLite write count and render cost measured before vs after, and the debounced-save pattern documented in specs/10-reactive-data.md / kit/docs/app-structure.md

## Log

- 2027-01-01T19:22Z Owner (2027-01-01): "Debounce or throttle." Aligns with Kit #21942: debounce on short pause (~300-500 ms) combined with a bounded max-wait throttle (<= 2 s during continuous typing so a crash/power cut loses minimal text), plus immediate flush on switch/create/blur/onClosing and never letting live-query ticks overwrite held local edits.
- 2027-01-01T19:22Z Begun (kit/t3099-notes-debounce). First it is measured what a keystroke costs today, in a small and in a large library. Then the text that the list does not show is written after a short pause, and at once before anything that leaves the note: another note, a search, the window losing focus, closing, Quit, the end of the session.
  - The price, to be said openly: after a crash the last moment of typing, two seconds at most, can be missing. Today it is nothing.
- 2027-01-01T19:22Z started
- 2027-01-01T19:22Z Worktree made on kit/t3099-notes-debounce from main. Measuring main first: 1,000 notes with an open note of 200 KB, and 20 notes of 1 KB.
- 2027-01-01T19:29Z Measuring main on hosted arm64 and x86_64 (runs 53187835782, 53187845210). Meanwhile writing the held edit: text stays in memory, one write after 400 ms without a key and at the latest after 2 s. The 40 old tests pass when they write at once; new checks next.
- 2027-01-01T19:36Z Before, on main (hosted runners, software painter, 1,000 notes with an open note of 200 KB): each key does 1 UPDATE, 2 live queries, 1 list render, 1 editor render.
  - The UPDATE of the 200 KB note is the slow part: 9.4 ms a key on average on arm64 at 10 keys a second, worst handler 240 ms; key to frame p95 148 ms (arm64, 10/s) and 80 ms (x86_64, 30/s).
  - A small library costs 7 to 9 ms a key. The place is already written at most once in 5 s while typing, by the editor itself.
- 2027-01-01T19:40Z After (f8e07c1fbd), same runs and load: 0.02 to 0.05 UPDATEs and 0.04 to 0.1 live queries a key, no list render for body keys, 1 editor render.
  - Key to frame with the 200 KB note, median/p95/worst ms: arm64 30/s was 9/33/48, now 10/11/13; x86_64 30/s was 34/80/91, now 12/13/14.
  - Real keys in a window (runs 53188961572, 53188967722): 17 of 18 checks on both; the undo check failed and is being compared with main.
- 2027-01-01T19:45Z Handing over: kit/t3099-notes-debounce f8e07c1fbd holds the change, pushed. The window checks are running once more with one corrected check (undo behaves as on main). Notes for the next agent are in the handoff folder.
- 2027-01-01T19:45Z Built and measured (kit/t3099-notes-debounce, f8e07c1fbd); not landed. With 1,000 notes and a note of 200 KB open, the time from a key to the picture, 95th of 100: at ten keys a second 148 ms before and 12 after on arm64, 17 and 16 on x86_64; at thirty a second 33 and 11, and 80 and 13.
  - One write for every key before; now one for 20 to 50 keys. A key in the body draws the list no more.
  - After a crash at most the last two seconds are missing.
  - Left: one more run of the window’s check on both processors, a second window and an input method in the real app, a test that Retry and Save a Copy write held text first, and a reader who looks for lost text.
- 2027-01-01T19:54Z Carried on by two fresh agents at f8e07c1fbd: one finishes the window's check on both processors and the two open tests, the other did not write the change and looks for any way to lose text.
- 2027-01-01T19:54Z Read runs 53189875808 (arm64) and 53189883094 (x86_64): 63 of 63 tests and 17 of 18 window checks on both; only the undo check is BAD, from the faulty edit of the script. The corrected script is running again on f8e07c1fbd.
- 2027-01-01T19:59Z Independent review of f8e07c1fbd: not yet to land. A write refused once and saved by the next key, before the refusal is drawn, leaves old text over every note and later typing is silently not written; the two second limit also fails if the clock is set back. Probes are on kit/t3099-review.
- 2027-01-01T20:05Z On f8e07c1fbd the corrected window check passed 18 of 18 on arm64 and x86_64 (runs 53191022137, 53191029140). Added tests for Retry and Save a Copy with another editor's held text (25aba04eca).
- 2027-01-01T20:05Z A reading found a loss of text: a refused write followed by a good one before it was drawn left old text over every note. Repaired in 7e0d7461ac, with the two seconds now measured on a clock that is not set back. 68 of 68 tests; the three new ones fail without the repair. Window checks are running on both processors.
- 2027-01-01T20:20Z On the repaired head 7e0d7461ac the window check passed 44 of 44 on arm64 and x86_64 (runs 53192321723, 53192331906): a refused write with Close and Quit, and fast typing with writes refused.
- 2027-01-01T20:20Z The same check with the app before the repair lost text in a real window on x86_64 (run 53193124883): of 1501 typed keys the library held 555 and the other note did not open. On arm64 it did not happen in three tries (run 53193117474).
- 2027-01-01T20:20Z checked: Notes debounces SQLite writes for body edits past the title/excerpt (and for keepPlace), avoiding per-keystroke SQLite writes and unnecessary sidebar list re-renders while keeping title/excerpt updates responsive
- 2027-01-01T20:20Z The loss that the reader found is repaired (7e0d7461ac), and it was real: without the repair, one of three tries in a window on x86_64 kept 555 of 1,501 typed keys. With it the window's check passes 44 of 44 on both processors, and 68 tests (53192321723, 53192331906).
  - As the fault comes only now and then, the passing runs alone do not prove it gone; a test that makes the order happen each time does. The same reader goes over the repair before it goes to Kit.
- 2027-01-01T20:23Z Second reading, of the repair 7e0d7461ac: it may land; both findings are repaired and the three new tests fail without it. One case outside today's one-window app: a closing editor whose write is refused now drops text that a second editor was showing.
- 2027-01-01T20:24Z checked: Pending debounced saves flush cleanly on note switch, create, blur, and Quit/onClosing with existing conflict detection, Retry, and unfinished-work guarantees intact (covered by automated tests)
- 2027-01-01T20:24Z May land: the same reader went over the repair and found no loss that a person can meet (kit/t3099-review, e34ec4a9ea). The coordinator has read the change. It goes to Kit for desktop 95.
  - One fault is left for later, as it needs a second window, which Notes does not have (T3111).
  - Not tried: an input method for Chinese or Japanese, an installed image, the M1 Air.
- 2027-01-01T20:24Z For desktop 95. Kit reads it after 94 has landed, and puts the rule for text that is saved after a pause into spec 10 and the guide for apps
- 2027-01-01T21:06Z Read by the Kit coordinator at 1c91db4e57, every line of the source: right. It is the first piece to be joined into desktop 95. One question to Apps about the list's words when the language changes while Notes is open
- 2027-01-01T21:07Z Kit's question is answered: the list's words follow the language, nothing to change
- 2027-01-01T23:23Z On main with desktop 95 (238692235e; kit 53209731947 and desktop 53209782582, both processors, no failure).
- 2027-01-01T23:23Z done
- 2027-01-01T23:23Z checked: Keystroke SQLite write count and render cost measured before vs after, and the debounced-save pattern documented in specs/10-reactive-data.md / kit/docs/app-structure.md
- 2027-01-02T02:25Z On the build of 53219419430, x86_64 VM: nothing missing after 8 times typing, a pause of 0.1 to 2.5 s, typing and Quit on the last key (gh-53234016023).

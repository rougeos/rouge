---
id: T2303
title: Web view: text from a typing method does not reach a page's field
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T22:07Z
---

## Goal

Text put together by a typing method (an accent, Chinese, Korean) never reaches a field of a web page. It was seen on Linux, in the web view's own trial program, at every screen scale (T1688). No place for the caret is told either, so a typing method's list would not know where to stand.

Whether an app's page is hit in the same way, and whether macOS is, is not known yet.

## Done when

- [x] It is shown where the text is lost, on Linux and on macOS
- [x] Text from a typing method arrives in a page's field, and the page tells where its caret is
- [x] A check types it that way into a page and was seen red without the repair

## Log

- 2026-12-28T08:45Z Where the text is lost: in two places, one after the other.
  - 1. The engine's program gives the Embedded Framework composed and committed text without a range, and the framework does nothing with it. Seen on Linux in the trial program; the repair and its check are on kit/t2303-page-text (head 63ea5b288). The check, web-probe states, is red without the range (gh-52254856132) and green with it on Linux and on macOS (gh-52258013341), both on the branch of T2054.
  - 2. The app's surface element sends a page keys only: neither text while it is made nor text that is kept. Read in crates/backend-rune/src/surface.rs, not seen in a running app. So a page in an app is hit in the same way, on both systems, until this half is there too.
  - What is left:
  - the app's half (2);
  - that the page's caret is told while a text is made, so that the list of words stands beside it (looked at in the run of this branch, gh-52259440972);
  - the line under a text while it is made: the engine is told of none today;
  - a word taken back, to be written again, which nothing on the way knows yet.
- 2026-12-28T08:55Z The engine's half is ready: kit/t2303-page-text, head 63ea5b288, passed on that head (gh-52259440972, Linux): states 14 of 14 with the real engine.
  - The page tells its caret's place now, once, with the first composed text. Open there: it is not told before something is composed, and it is not taken back afterwards.
- 2026-12-28T09:02Z The app's half is agreed with kit-coordinator, a trial first, no code before its result:
  - the surface element hears the typing method and sends the page what is made and what is kept;
  - the engine tells the app which kind of field has the focus in the page, and its place; a page is believed only while it has the keyboard, its place is cut to the view, and what it says can only turn the typing method off for itself;
  - before the first letter the place is the lower left corner of the field's box.
  - The trial asks the real engine what it says of a field in a frame of another site, one reached by Tab, one a script focuses and one made editable later (gh-52262044840, Linux).
  - A difference from a browser that stays: a page's script sees no key while a word is made; a browser sends a stand-in key there.
- 2026-12-28T09:11Z The trial on Linux (gh-52262044840, 26 steps with the real engine): the engine tells a field and its kind each time one takes the focus, by a press, Tab, a script or as the page loads, and in frames.
  - It does not tell a box that is made editable while it has the focus, nor a field whose kind changes meanwhile; and the place of a field in a frame of another site is counted from that frame. So the way that was planned does not hold as it is. A second way is with kit-coordinator; nothing is built.
- 2026-12-28T09:16Z A second trial runs on Linux (gh-52264289142), agreed with kit-coordinator: the engine is also asked for the element that has the focus, after each press, letter and composed text and after what the engine says by itself. 30 steps, with frames in frames, a page that has no time to answer, and an answer that comes after the focus has moved.
  - Settled for the real piece: a field that was ever a password's, or changed its kind while it had the focus, counts as a password's until the focus moves; one that could not be looked up gets no typing method.
- 2026-12-28T09:24Z The second trial holds on Linux (gh-52264289142, 30 steps, scale 1 and 2): asked after each input and after what the engine says by itself, it tells a box that became editable, a field that became a password's, one that is only read, and the place after scrolling.
  - An answer that comes after the focus has moved is known as such and dropped. A page with no time to answer costs no key: all that was typed meanwhile was in the page.
  - The place of a field in a frame of another site is found through the documents above it, two levels deep too, when one frame there has that address.
  - The same trial runs on macOS (gh-52265560679).
- 2026-12-28T09:32Z The app's half begins on kit/t2303-app-half, on top of T2054's last branch, as both change the engine's program. Agreed with kit-coordinator (#15367): a field whose kind is known and whose place is not still gets the typing method, with the list in the view's lower left corner until the first letter; a kind that is not known gets none.
- 2026-12-28T09:34Z The second trial holds on macOS too (gh-52265560679), with the same answers as on Linux. The app's half is being written: the caret that the engine tells now says whether it is a password's, and composed text goes to the surface that has the keyboard.
- 2026-12-28T09:54Z The app's half runs with the real engine on Linux (gh-52268112910): a field, a password's, a box that is made a field, a field in frames of other sites, an editor all over the page, and none once the page or its frame is gone. That job was red for lints and for two tests of mine that did not draw a frame. The second one runs, with an input method of the session in the behavior part beside it, and real keys on a Mac.
- 2026-12-28T10:45Z The behavior part passes with an input method of the session (gh-52271497759), and its three faults are seen. All 27 faults of the unit tests are seen (gh-52270931611). Of 11 things left out of the real engine 10 were seen by their own check (gh-52272823509); the check of a frame that is gone was too weak, is stronger now, and all 11 run again (gh-52278599169).
  - Composed text without parts was painted on yellow in the page; it gets a thin line now.
  - Open, and before the hand-in: on a hosted Mac a press in the app's own field beside a web view did not give it the keyboard (gh-52275535337). The same presses will run with and without this piece.
- 2026-12-28T10:47Z One rule more in the engine: only the element of the frame that the browser itself knows to have the keyboard counts, so another frame's word can turn the input method off and never on. With a test; not run yet.
  - Next is the press in the app's own field on a Mac, first on main without this piece, as kit-coordinator asked. It waits for the Mac job of T2054's whole run (52278449760).
- 2026-12-28T11:05Z All 11 things left out of the real engine are seen by their own check now (gh-52278599169), the frame that is gone among them. Composed text without parts has a thin line in the page, seen in that run's picture.
- 2026-12-28T11:19Z cf877dece: only the frame that the browser knows to have the keyboard counts, and a thin line under composed text without parts. The Linux check is green with it (gh-52279861433: the units, the engine 13 of 13, 25 checks of its states). The unit tests' 28 faults are still running (gh-52279824590).
  - The press in the app's own field on a Mac runs now, first on main as it is, then with this piece (gh-52283998526).
- 2026-12-28T11:20Z All 28 faults put back into the unit tests are seen (gh-52279824590).
- 2026-12-28T11:36Z The press in the app's own field on a Mac is no fault, neither on main nor with this piece (gh-52283998526): a question of the hosted Mac's own lay over the middle of the field. Beside it the field takes the press and the letters on both.
  - In the same job, with real keys: a word that is open in the page is written there when the app's own field is pressed, and an accent after that is the field's alone.
  - The whole run on cf877dece is started.
- 2026-12-28T11:42Z 0f4e9a251: found on reading the piece again. The place of a frame counts only from the document that holds it, and only for the frame that was asked for; before, the number of the focus alone was looked at. With a test and its fault.
  - The whole run on cf877dece is replaced by one on this head; the Linux check (gh-52287622880) and the 29 faults of the unit tests (gh-52287637333) run beside it.
- 2026-12-28T12:10Z On 0f4e9a251: the Linux check is green (gh-52287622880: 75 and 19 tests of the web crate, 18 of the surface, the engine 13 of 13, 25 checks of its states), and all 29 faults of the unit tests are seen (gh-52287637333). The whole run (52287642125) is green on macOS 15 and arm64 so far.
- 2026-12-28T12:21Z The app's half is handed in: kit/t2303-app-half at 0f4e9a251, with T2054's 51fc09a07 in it.
  - The whole run is green, 52287642125: 39 jobs, macOS 15 and 27 and x86_64 among them. With the real engine: Linux on this head (gh-52287622880), macOS before the last two commits (gh-52273194872, gh-52283998526).
  - Faults put back and seen: 29 in the unit tests, 11 in the real engine, 3 in the behavior part.
  - Open, as agreed: a written word is not taken back; a dead key in a password's field on macOS waits for T1979; our desktop's own test text.
- 2026-12-28T12:47Z Handed over. kit/t2303-app-half at 0f4e9a251 is pushed and ready to land after T2054's 51fc09a07, which is in it; its whole run is 52287642125, green.
  - Left: landing it, and a build together with main of today. No job is running.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T13:44Z checked: It is shown where the text is lost, on Linux and on macOS
- 2026-12-28T13:44Z checked: Text from a typing method arrives in a page's field, and the page tells where its caret is
- 2026-12-28T13:44Z checked: A check types it that way into a page and was seen red without the repair
- 2026-12-28T22:07Z done

## Result

Text from a typing method reaches a page's field, and the page tells where its caret is. On main since the 59th build (dee5decaf), all three items checked.

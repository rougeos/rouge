---
id: T2859
title: Web view: an app's shortcuts over a page that has no use for them
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-02T07:13Z
---

## Goal

While a web page has the keyboard, an app's own shortcuts do nothing: Close Window, New Tab and Find go to the page and end there, also when the page has no use for them. Only Quit reaches the app (T2852).

In the browsers people know, three kinds are told apart: a few that a page can never take (new tab, close tab, new window), those that a page may take first and the browser gets when it does not, and those that are the page's alone.

To decide first: which commands are in the first kind for a browser and for an app that shows a page inside itself, and how an app says so.

## Done when

- [x] A key that a page leaves unused comes back to the window's commands, once, by a check over the real engine
- [x] An app can name commands that a page never takes, and Close Window is among them by default or the task says why not
- [x] Typing, editing chords and a page's own shortcuts work as before, by the same checks

## Log

- 2027-01-02T02:19Z Moved by Kit to the start of Desktop 98, beside the owner's two (T3181, T3183), as it waits for neither. What is decided:
  - A page never takes Close Window and Quit, nor the commands that the app names as its own for the web view
  - Every other shortcut that the app has bound goes to the page first, and comes back to the window if the page leaves it unused
  - Cosmos names its own: New Tab, New Window, Close, and the address (Command-L). Reload, Back and Forward go to the page first
  - The web view's point of T3168 is done here; the terminal's and Command-period stay there
- 2027-01-02T02:20Z Agreed with Apps, the list for Cosmos included. One case more for the checks, from Apps: a page that hangs never says whether it used a key, and that is when a person wants Reload.
  - Lean: while the page is known not to answer, Reload, Stop, Back and Forward go to the app at once
  - No key acts twice: an answer that comes late changes nothing any more
- 2027-01-02T04:13Z started
- 2027-01-02T04:13Z Agent t2859-page-keys begins: reading T2852's code and the command registry, then the rules agreed in this log.
- 2027-01-02T04:21Z First version pushed (962cd8be80): a page is given a key first and gives back what it did not use; Close Window, Quit and the app's named commands never reach it; a page that does not answer for 2 s leaves Reload, Stop, Back and Forward to the app.
  - Command tests pass here (81). Three hosted arm64 jobs started: Rust tests and lints, the web-view part with the stand-in engine, and web_keys.py with the real engine.
- 2027-01-02T04:50Z Hosted arm64 at 383c5fc87b: Rust tests and lints passed. Web-view part with the stand-in engine: one failure, a wrong expectation of the check (with the logo key as command key the app does a field's Undo itself), corrected in 634b9fa0d5.
  - Running: the real-engine check on arm64, and the web-view part on x86_64.
- 2027-01-02T05:21Z Stand-in web-view part passed on x86_64 (0 failed). The first real-engine run on arm64 judged nothing: the engine showed no page, as it refuses to run without its walls in the job's container. Started again on both processors with --no-sandbox, a development run's switch.
- 2027-01-02T05:43Z Real engine on arm64 and x86_64 (634b9fa0d5): all but one check per command-key setting passed, over pages that use the key, use none, have a text field, and hang. The one: after a Reload of a hung page the address was asked again but the page could not show it, its script still running. Fixed in 41dee59fe3 (Reload, Back and Forward end the script of a page that does not answer); running again.
- 2027-01-02T06:26Z checked: A key that a page leaves unused comes back to the window's commands, once, by a check over the real engine
- 2027-01-02T06:26Z checked: An app can name commands that a page never takes, and Close Window is among them by default or the task says why not
- 2027-01-02T06:26Z checked: Typing, editing chords and a page's own shortcuts work as before, by the same checks
- 2027-01-02T06:26Z All green at 6da209ac09 (branch kit/t2859-page-keys).
  - Real engine on arm64 and x86_64: web_keys.py --real, 0 failed, over pages that use the key, use none, have a text field, and hang (with --no-sandbox, as a job's container needs).
  - Stand-in web-view part: 0 failed on both. Rust tests, lints and the engine's compile passed on arm64.
  - Not checked: macOS (not compiled); the engine with its walls on. A whole workflow run is needed before landing.
- 2027-01-02T06:31Z Coordinator: read whole and joined into Desktop 98 (kit/joint-98 fba4c8e02a). Only a key that the person pressed can come back to the window, and once. Left: 98's whole run, macOS included, and a look at it on the running system.
- 2027-01-02T07:13Z On main with Desktop 98 (3674a48aae); the whole run is green on both processors and macOS compiles and passes. Left: a look in Cosmos on the running system, with the engine as it is shipped.

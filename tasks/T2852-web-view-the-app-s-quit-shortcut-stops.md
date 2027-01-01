---
id: T2852
title: Web view — The app’s Quit shortcut stops working when the page has focus
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T503
---

## Goal

Cosmos on kit/t503-quit at ff31cc42bf has one enabled app.quit command with Mod+Q and no conflict. It uses CommandWindow and the normal window Quit action.

A focused web page can take that key from the app.

- In a window with a TextInput and a WebView, load a local page with a textarea that calls preventDefault on modified key events.
- Click the textarea and type q. Press Ctrl-Q on the Control setting or Command-Q on the Command setting.
- Focus the address field in that same window and try the same shortcut.

In arm64 run 52892017370 the page received both the press and release and the app stayed open. The address field let the app quit normally.

The recorded page events have key q and keyCode 81. The physical code was reported as Digit3 even for plain q.

## Done when

- [x] The enabled standard Quit command reaches the window once from either focus, under both shortcut settings. The app can run its usual unfinished-work check.
- [x] The page receives plain q and keeps normal typing. It receives neither edge of the active Quit shortcut. Check both Linux architectures with a live page.

## Log

- 2026-12-31T03:25Z started: Read the fault and the code. Causes: the surface element sends every key to the engine, Quit included; the engine is given macOS key codes made from the character, which Linux reads as X key codes.
- 2026-12-31T03:28Z Wrote the checks first (stand-in and a live page), pushed, and started them on hosted arm64 against the unrepaired code.
- 2026-12-31T03:43Z Red on hosted arm64 before the repair, over the stand-in engine: the page got Quit's press and release, the app did not quit, and every key reached the engine with no place (20 failed; run gh-52894589733). Repair pushed; command tests (55) and kit-core and kit-web tests pass on arm64.
- 2026-12-31T03:49Z State for a hand-over. Head 289d1b4355 on kit/t2852-page-keys, pushed.
  - Repaired: Quit over a focused page (the surface leaves the chord to the window's commands, which publish the strokes of Quit while it can run); on Linux a page is told the place of each key; modifiers pressed by themselves reach a page.
  - Red before, on hosted arm64: runs gh-52894589733 (stand-in engine) and gh-52894026454 (live engine), 20 failed each.
  - Green so far, arm64: command tests 55, kit-core and kit-web tests and clippy (gh-52894088810, which ended red only on an app test that needs the native module, not built in that job); type check and the surface tests (gh-52895587546).
  - Still running: stand-in check gh-52895960612; live engine gh-52896615794 (arm64) and gh-52896627996 (x86_64).
  - Left: read those three, then land. No full workflow run yet.
  - Other commands over a page, not changed: close window, new tab and find never reach the app while a page has the keyboard, whether the page prevents them or not.
- 2026-12-31T04:17Z Green on both processors, hosted. Live engine: arm64 gh-52896615794 and x86_64 gh-52896627996 (head 289d1b4355, 0 failed, every key's place judged by a page). Stand-in: arm64 gh-52897215160 and x86_64 gh-52897226366 (head 7cbc859d1e, 0 failed). The two heads differ only in the stand-in engine and its side of the check.
  - Head is 7cbc859d1e, pushed.
  - Left: read gh-52900078648 (the whole web-view part on arm64, started last, for the older web checks over these changes); then the full run at the join, which is the first compile of this on macOS. web_page.py with the live engine was not run.
- 2026-12-31T04:28Z The whole web-view part passed on hosted arm64 at head 7cbc859d1e (gh-52900078648, 153 s for the part). All runs are read; ready to land. Not checked: macOS (first compile is the full run at the join), web_page.py with the live engine.
- 2026-12-31T04:28Z Read by the coordinator and accepted at 7cbc859d1e; the last run, the whole web-view part on arm64, is green (gh-52900078648). A page hears a modifier only while it has the keyboard, by the renderer's own rule. Joined in kit/joint-84 (the 84th build). Which other commands of an app work over a page is a task of its own
- 2026-12-31T05:32Z assigned: kit-coordinator
- 2026-12-31T10:51Z checked: The enabled standard Quit command reaches the window once from either focus, under both shortcut settings. The app can run its usual unfinished-work check.
- 2026-12-31T10:51Z checked: The page receives plain q and keeps normal typing. It receives neither edge of the active Quit shortcut. Check both Linux architectures with a live page.
- 2026-12-31T10:51Z done

## Result

On main with the 84th desktop build. The Quit shortcut reaches the app once, also while a web page has the keyboard, and the page still gets a plain q. Checked with the real web engine on both processors.

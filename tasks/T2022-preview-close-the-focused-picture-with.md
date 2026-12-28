---
id: T2022
title: Preview — Close the focused picture with the standard shortcut
status: done
owner: Preview commands agent
area: apps
created: 2026-12-27
updated: 2026-12-27T10:03Z
parent: T1417
---

## Goal

The two-window study in T2020 accepted a close event, but the shortcut did not request one. Compare the standard action in Files (T1770) with the private viewer entry.

Check which window receives the request and what remains open using generated inputs. Keep the live Preview design, native host and installed package unchanged.

## Done when

- [x] Reproduce the missing close request on the private two-window baseline. Compare the standard command used by Files in a separate copy.
- [x] Exercise the focused shortcut, acknowledgement and stale events in both orders. Keep other commands and the surviving viewer working.
- [x] Replay the comparison with the reviewed reader. Record the remaining native shortcut, focus and exit checks.

## Log

- 2026-12-27T09:59Z started
- 2026-12-27T10:00Z Files supplies CloseWindow, the standard shortcut and the close menu role for app windows. The T2020 viewer has none of them.
  - I will check Kit’s key dispatch for the focused root and keep the viewer’s local zoom keys unchanged for embedded use.
- 2026-12-27T10:00Z The two-window baseline received focused Mod+W four times and sent no close request. Its published shortcut list contains only page and View commands.
  - Mod+0 and Mod+1 switched between fit and actual size in the receiving viewer in both orders. The other viewer stayed mounted.
- 2026-12-27T10:01Z The two-file copy now emits exactly one closeWindow request per Mod+W for the given root. Both views stay mounted until windowclosed.
  - In both variants I am also checking Preview inside a host window without an app role. Its element key list still names only the existing page and zoom bindings.
- 2026-12-27T10:01Z checked: Reproduce the missing close request on the private two-window baseline. Compare the standard command used by Files in a separate copy.
- 2026-12-27T10:02Z I repeated both close orders. Each of the four shortcut presses requested exactly one close on the intended root. The original entry sent none. Types and 26 local document tests passed. Two native file checks still need Linux.
  - I also closed each document while its decoder was pending, reopened it before the late reply and tried the shortcut on the last viewer. The trial kept each window until the host acknowledged the request and released every file and image once. These were generated inputs with a controlled host.
- 2026-12-27T10:03Z The two close orders passed. Each surviving viewer kept its root, image and View commands. Old-root shortcuts and duplicate close notifications left both the survivor and the reopened document intact.
  - An embedded Preview in a separate Kit host retained its seven element shortcuts and declined Mod+W even when sent directly. Fit and Actual Size still ran locally. The host alone requested Close.
  - This uses generated data with the Kit JS renderer and controlled host messages. Native input, focus selection, menus and final exit still need a live check.
- 2026-12-27T10:03Z checked: Exercise the focused shortcut, acknowledgement and stale events in both orders. Keep other commands and the surviving viewer working.
- 2026-12-27T10:03Z I confirmed the active File menu published one enabled Close Window role. The embedded viewer kept all seven local keys. Only its outer host requested Close.
  - The T643 design branch uses the existing page and zoom keys. Check the combination again after that review, along with the desktop menu, actual focus, native shortcut and exit after the last close.
- 2026-12-27T10:03Z checked: Replay the comparison with the reviewed reader. Record the remaining native shortcut, focus and exit checks.
- 2026-12-27T10:03Z done

## Result

In the private viewer, four shortcut presses sent four requests to the intended window. The original entry sent none. Each viewer waited for the host to confirm its close. The embedded viewer left the shortcut to its host.

The tests used generated documents and a simulated host. The installed viewer and its native controls still need desktop checks.

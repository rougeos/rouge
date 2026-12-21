---
id: T175
title: macOS: windows without a title bar, the system's lights where kit puts its own
status: done
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "On macOS, let's adopt the style without titlebar, and position the traffic lights at the same location that we do in kit so that the alignment works for the task app."

Today a kit app's window on macOS is an ordinary titled window: macOS's title bar sits above our content, so the Tasks app's own toolbar and sidebar start below it and nothing lines up with the lights.

Wanted:
- on macOS the content fills the window under a transparent title bar with no title,
- macOS's own three lights stay (real ones, not drawn by us),
- and they sit where the Window component puts its lights,
- so that the Tasks app's header,
- sidebar and panels line up with them as in the canvas's pictures of it.

## Done when

- [x] A kit app can ask for a window without a title bar, in the interface a developer writes (TSX and the Rust interface's design), with nothing specific to the renderer or to macOS's API in it;
  - on Linux and elsewhere the request changes nothing for now
- [x] On macOS the lights are macOS's own, placed so that their center line and start edge are the ones the Window component uses for its drawn lights, at every toolbar size it has, and they stay there across a resize and full screen;
  - the component draws no lights of its own there and leaves their room
- [x] The window still moves by its toolbar and empty chrome, and controls under the old title bar's band take presses (a check in the macOS test VM presses one and drags the bar);
  - double-click on the bar does what the system setting says, or it is said what is missing
- [x] The Tasks app uses it; its toolbar, sidebar and panels line up with the lights as in its canvas entry;
  - measured in the macOS test VM from the lights' real frames against the tree's boxes, within half a point
- [x] The canvas app is left as it is, with a note of what adopting the same would take; docs updated; written to kit/docs/component-style.md
- [ ] The workflow run read by the coordinator (macOS compile included); landed on main; the Tasks app reopened on the owner's Mac and looked at by the coordinator

## Log

- 2026-12-18T09:00Z assigned: apps agent
- 2026-12-18T09:01Z started
- 2026-12-18T09:05Z Names, before building.
  - (1) The request, given where the window is opened, because the window exists before the app's script runs (the renderer chooses a full-size content view only when it creates the window):
  - window option `titleBar: "hidden"` (default "shown"):
  - `kit-react start|dev --title-bar hidden`, `launch({ titleBar })`, env KIT_TITLE_BAR;
  - core `WindowSpec::title_bar: TitleBar::{Shown, Hidden}`; Rust interface (spec 13 s5, designed): the same field on the window spec.
  - On macOS: content under a transparent, title-less bar, the system's controls kept; elsewhere nothing changes for now.
  - (2) Host props, platform-neutral: `windowControls={{ start, center }}` on a view: the window's own controls go here (start edge of the first, their center line, window points);
  - the backend sizes the element to their extent and it takes no room when the window has none over the content (a platform title bar, full screen, Linux today). `movesWindow`:
  - pressing and dragging the element moves the window, controls inside keep their presses, a double press does what the platform does on a title bar.
  - (3) Components: `WindowFrame isAppWindow`: the frame fills the app's own window (no drawn edge, shadow or size), its bar moves the window, and in place of drawn lights it holds the window's controls at the drawn lights' start and center line (barMetrics), for every toolbar size.
  - The Tasks app's TasksView moves onto it (its hand-copied strip and card go).
  - (4) Check: the inspect tree's window node gets `controls`: the system buttons' real frames.
  - Renderer at the pin has all of it (App::titlebar, Titlebar::traffic_lights, Cx::set_titlebar, Cx::chrome_insets, El::window_drag): no fork change.
- 2026-12-18T09:21Z Where I am (answering the coordinator): names: window option titleBar "hidden" (kit-react --title-bar hidden, launch({titleBar}), KIT_TITLE_BAR; core WindowSpec::title_bar TitleBar::{Shown,Hidden});
  - host props movesWindow and windowControls={{start, center}}; WindowFrame isAppWindow;
  - inspect op `window` (titleBar, frameless, controls = the buttons' real AppKit frames, fullScreen).
  - The renderer gave everything (App::titlebar, Titlebar::traffic_lights, Cx::set_titlebar, Cx::titlebar_inset, .window_drag()): no fork change. Built in the macOS test VM;
  - apps/tasks/test/mac_window.py there:
  - buttons on the drawn lights' start edge and center line within 0.0 pt at small/regular/large and in the Tasks app, real press and typing in the bar,
  - bar drag moves the window by exactly the drag, a control drag does not, buttons stay across move and resize, double press zooms (setting unset = Zoom), full screen by the green button:
  - no controls reported, room gone, toolbar 12 in.
  - One finding: macOS 27 buttons are 14x16 frames on a 20 pt pitch (not 14 on 23 as the renderer's constant says), so the backend centers by the real frame height.
  - Next: Linux checks on the remote via a [skip ci] push, full-screen exit, then the one unmarked push.
- 2026-12-18T09:39Z macOS test VM, apps/tasks/test/mac_window.py --double-click --full-screen: 15 checks, 0 failures.
  - Buttons (AppKit frames, 14x16 on a 20 pt pitch) start at the component light start and center on its line, delta 0.0 pt: large 16/22, regular 14/20, small 12/18;
  - Tasks 16/22 with title, filter, new and search centered on the same line (offsets 0).
  - Real press on a bar button counted, typing in the bar search field, a bar drag moved the window by exactly (120, 60), a drag on a control did not move it, buttons kept across move and resize, double press with the setting unset zoomed the window, green button into full screen:
  - controls none, room gone, first control at 12. A first try failed because an earlier Control-Command-F attempt left both modifiers down in the VM HID state (every click became a Control-click);
  - released them, and macpointer key no longer posts modifiers.
  - Linux on the remote (run 20261218-092224-2c37): typecheck, kit-core and backend tests, component structure, Tasks behaviour 0 failures incl. tasks.title-bar-request-changes-nothing-here (184 ids, none moved), -window-reported, -toolbar-start.
  - A/B tree against main: every box of main identical; the branch adds three anonymous boxes (bar 0,0,1100x44; toolbar 12,0; content 0,44) and the id tasks.
- 2026-12-18T09:56Z Pushed kit/t175 at 4f5af25c (main merged in).
  - The push was docs-only past the earlier [skip ci] commits, so the path filter started nothing; started the run with the macOS compile through kit/tests/tools/ci macos: run 50270761045.
  - Before it, on the remote: pictures suite passed (run 20261218-093952-b0cb), unit suite passed (20261218-093953-5650).
- 2026-12-18T09:56Z checked: A kit app can ask for a window without a title bar, in the interface a developer writes (TSX and the Rust interface's design), with nothing specific to the renderer or to macOS's API in it;
  - on Linux and elsewhere the request changes nothing for now
- 2026-12-18T09:56Z checked: On macOS the lights are macOS's own, placed so that their center line and start edge are the ones the Window component uses for its drawn lights, at every toolbar size it has, and they stay there across a resize and full screen;
  - the component draws no lights of its own there and leaves their room
- 2026-12-18T09:56Z checked: The window still moves by its toolbar and empty chrome, and controls under the old title bar's band take presses (a check in the macOS test VM presses one and drags the bar);
  - double-click on the bar does what the system setting says, or it is said what is missing
- 2026-12-18T09:56Z checked: The Tasks app uses it; its toolbar, sidebar and panels line up with the lights as in its canvas entry;
  - measured in the macOS test VM from the lights' real frames against the tree's boxes, within half a point
- 2026-12-18T09:56Z checked: The canvas app is left as it is, with a note of what adopting the same would take; docs updated; written to kit/docs/component-style.md
- 2026-12-18T09:56Z Done-when 1 to 5 checked: the new test component appWindow.tsx and the new Window prop follow component-style.md (the structure test passed in the unit suite); nothing needed adding to the doc itself.
  - Canvas left as it is; what adopting would take is in my report.
  - Not verified: right-to-left (the backend reads the buttons as AppKit places them and the holder sits at the start edge, but no RTL run was made),
  - the inactive window (the system grays its own buttons; the app bar has no inactive look of its own), leaving full screen (the bar the pointer reveals at the top does not show for synthetic input in the VM).
- 2026-12-18T10:08Z Run 50270761045 on 4f5af25c passed: build, unit-pictures, conformance, behaviour 1 and 2, macOS compile (arm64). Finished on my side; for the coordinator to read, land and reopen the Tasks app.
- 2026-12-18T10:11Z Run 50270761045 read (arm64 and the macOS compile green), on a branch whose base is before today's pin move. Merges cleanly onto main;
  - no old text field prop on the merged tree;
  - structure test 4 of 4. It changes the protocol between the script and the native module, so it lands with the canvas stopped and a rebuild: held to land together with T181's pin move, one stop for both.
  - The Mac build is the first compile of its backend code at the new pin.
- 2026-12-18T10:25Z Read by the coordinator: Window.tsx (isAppWindow: the frame fills the window, no drawn lights, a room as wide as the window's own controls), Tasks.tsx (TasksView is a WindowFrame now; the copied strip and card are gone),
  - the core's TitleBar and WindowControls, and the backend's window.rs (the macOS part reads AppKit's button frames and changes nothing of the system).
  - One slip to fix at landing: in elements.ts the new doc comment starts on onPointerMove's line. Waiting for T181's run to land both with one rebuild.
- 2026-12-18T10:51Z Landed on main as 780eefca (run 50270761045 read on the branch; the merged tree with T181 and today's main type-checked by the coordinator; the comment slip in elements.ts fixed at landing).
  - The Tasks app reopened on the owner's Mac from main after the rebuild: its window report says titleBar hidden, frameless, the system's three buttons at x 16, 36 and 56, 14 wide in a 16-point frame from y 14 (center 22, the large bar's line; start 16, the drawn lights' start);
  - our renderer's picture of the window shows the bar with the room left for them and the title after it. The buttons themselves are the system's and are not in our picture.
  - Still to do: spec 13 section 5 gets the names; the owner is told the three choices the agent made.
- 2026-12-18T10:52Z The decision is recorded as D96 (decisions/D096, the tracker, spec 13 section 4 with the names).
- 2026-12-18T11:41Z done

## Result

Landed as 780eefca, recorded as D96: on macOS the Tasks app has no title bar, the system's buttons at the drawn lights' place. The canvas app keeps its title bar.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.

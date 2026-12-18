---
id: T175
title: macOS: windows without a title bar, the system's lights where kit puts its own
status: in-progress
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:01Z
---

## Goal

The owner, 2026-12-18: "On macOS, let's adopt the style without titlebar, and position the traffic lights at the same location that we do in kit so that the alignment works for the task app." Today a kit app's window on macOS is an ordinary titled window: macOS's title bar sits above our content, so the Tasks app's own toolbar and sidebar start below it and nothing lines up with the lights. Wanted: on macOS the content fills the window under a transparent title bar with no title, macOS's own three lights stay (real ones, not drawn by us), and they sit where the Window component puts its lights, so that the Tasks app's header, sidebar and panels line up with them as in the canvas's pictures of it.

## Done when

- [ ] A kit app can ask for a window without a title bar, in the interface a developer writes (TSX and the Rust interface's design), with nothing specific to the renderer or to macOS's API in it; on Linux and elsewhere the request changes nothing for now
- [ ] On macOS the lights are macOS's own, placed so that their center line and start edge are the ones the Window component uses for its drawn lights, at every toolbar size it has, and they stay there across a resize and full screen; the component draws no lights of its own there and leaves their room
- [ ] The window still moves by its toolbar and empty chrome, and controls under the old title bar's band take presses (a check in the macOS test VM presses one and drags the bar); double-click on the bar does what the system setting says, or it is said what is missing
- [ ] The Tasks app uses it; its toolbar, sidebar and panels line up with the lights as in its canvas entry; measured in the macOS test VM from the lights' real frames against the tree's boxes, within half a point
- [ ] The canvas app is left as it is, with a note of what adopting the same would take; docs updated; written to kit/docs/component-style.md
- [ ] The workflow run read by the coordinator (macOS compile included); landed on main; the Tasks app reopened on the owner's Mac and looked at by the coordinator

## Log

- 2026-12-18T09:00Z assigned: apps agent
- 2026-12-18T09:01Z started

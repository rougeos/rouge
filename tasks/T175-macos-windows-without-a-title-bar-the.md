---
id: T175
title: macOS: windows without a title bar, the system's lights where kit puts its own
status: in-progress
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:21Z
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
- 2026-12-18T09:05Z Names, before building. (1) The request, given where the window is opened, because the window exists before the app's script runs (the renderer chooses a full-size content view only when it creates the window): window option `titleBar: "hidden"` (default "shown"): `kit-react start|dev --title-bar hidden`, `launch({ titleBar })`, env KIT_TITLE_BAR; core `WindowSpec::title_bar: TitleBar::{Shown, Hidden}`; Rust interface (spec 13 s5, designed): the same field on the window spec. On macOS: content under a transparent, title-less bar, the system's controls kept; elsewhere nothing changes for now. (2) Host props, platform-neutral: `windowControls={{ start, center }}` on a view: the window's own controls go here (start edge of the first, their center line, window points); the backend sizes the element to their extent and it takes no room when the window has none over the content (a platform title bar, full screen, Linux today). `movesWindow`: pressing and dragging the element moves the window, controls inside keep their presses, a double press does what the platform does on a title bar. (3) Components: `WindowFrame isAppWindow`: the frame fills the app's own window (no drawn edge, shadow or size), its bar moves the window, and in place of drawn lights it holds the window's controls at the drawn lights' start and center line (barMetrics), for every toolbar size. The Tasks app's TasksView moves onto it (its hand-copied strip and card go). (4) Check: the inspect tree's window node gets `controls`: the system buttons' real frames. Renderer at the pin has all of it (App::titlebar, Titlebar::traffic_lights, Cx::set_titlebar, Cx::chrome_insets, El::window_drag): no fork change.
- 2026-12-18T09:21Z Where I am (answering the coordinator): names: window option titleBar "hidden" (kit-react --title-bar hidden, launch({titleBar}), KIT_TITLE_BAR; core WindowSpec::title_bar TitleBar::{Shown,Hidden}); host props movesWindow and windowControls={{start, center}}; WindowFrame isAppWindow; inspect op `window` (titleBar, frameless, controls = the buttons' real AppKit frames, fullScreen). The renderer gave everything (App::titlebar, Titlebar::traffic_lights, Cx::set_titlebar, Cx::titlebar_inset, .window_drag()): no fork change. Built in the macOS test VM; apps/tasks/test/mac_window.py there: buttons on the drawn lights' start edge and center line within 0.0 pt at small/regular/large and in the Tasks app, real press and typing in the bar, bar drag moves the window by exactly the drag, a control drag does not, buttons stay across move and resize, double press zooms (setting unset = Zoom), full screen by the green button: no controls reported, room gone, toolbar 12 in. One finding: macOS 27 buttons are 14x16 frames on a 20 pt pitch (not 14 on 23 as the renderer's constant says), so the backend centers by the real frame height. Next: Linux checks on the remote via a [skip ci] push, full-screen exit, then the one unmarked push.

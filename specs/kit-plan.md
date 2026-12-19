# The desktop part's plan, in order

**Status: the working plan of the desktop's coordinator (the UI framework and the desktop environment), set on 2026-12-18. It is an order of work, not a set of decisions; it changes as bricks land. The board (`tasks/`) holds each item's state. The base system's plan is [os-plan.md](os-plan.md).**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on)." And on who does what: "Apple Silicon support is worked on by a different coordinator. You're responsible of UI framework + DE. That's all for now. Actual apps will also be a different coordinator."

So one test decides what this part works on next: **does it unblock someone building on top?** Two parties build on this part: the apps' coordinator, who will write real apps with the framework, and the base system, whose session (spec 34) runs our compositor. Work that only makes an existing brick better waits, unless the owner asked for it directly or it is a fault.

## What stands today

On `main`, checked in every run: the framework (a React renderer and a component library over our renderer, every component in one structure), running as a window on macOS and as a Wayland client on Linux; the canvas, where the owner reviews components and prototypes; the Tasks app; prototypes of desktop pieces drawn in the canvas (a desktop with windows, materials, Messages, Files).

Missing for others to build on: nothing of ours runs on our own OS; there is no compositor of ours in the tree (spec 02 has its design and an early proof); the desktop's pieces exist only as pictures in the canvas; an app has no command system and no localization; and there is no written path for an app that does not live in `kit/apps` (how it is created, built and packaged for our OS).

## The bricks, in order

| # | Brick | Why it is a brick | Task | State |
| --- | --- | --- | --- | --- |
| 1 | Our apps drawing on our OS's test image in a VM, under the image's example compositor: the list of what they need from the image, then a first run by a quick copy | "The DE on our OS" starts here, and it is how the owner judges the feel on Linux | T074 (parts 1 and 3), with the base system's T208 and T209 | first run done on the example compositor (numbers in `kit/docs/on-our-image.md`); being repeated under the real session (spec 34, in main's image since 2026-12-18) |
| 2 | The framework as elements of the image: Rust, the JavaScript side, Node, with the renderer's 14 GB compile measured on the runner that builds the image | Without it the desktop is never in an image | T074 (part 2), with the base system's T210 | started (plan and measurement proposal) |
| 3 | Our own compositor, smallest variant, as the session's one compositor unit (spec 34): one output, a scene drawn by our renderer, one client of ours | Everything of the desktop environment that is not an app's window lives in it or beside it | T236 (first stage: one output, the seat from logind, one window of ours, started by the session's tool on the dev image in a VM), then T106, T107, T120 | first stage on main (T236) and its outside review fixed (T239, 2026-12-19); in work: its element in the image (T240, with the base system's coordinator, two stages), the shell's processes on connections the compositor hands over with layer-shell only there (T241), and in the framework surfaces that are not windows plus a window's app id (T242); then the background as the first shell piece, the hand-over from the start-up picture, T106, T107, T120 |
| 4 | What an app is written with, beyond components: the command system (shortcuts and menus from one declaration), localization, an app's skeleton and its packaging for our OS | What the apps' coordinator needs on its first day | T094; T165, T170, T171; T244 (the skeleton and packaging, proposal first) | the command system is on main (T094; three choices with the owner); localization waits for the owner's four choices (T165); the skeleton and packaging proposal started 2026-12-19 (T244) |
| 5 | The desktop's pieces, each chosen by the owner from candidates in the canvas, then built as a piece of the shell: status items and their panels, overlays for a system change, notifications and their center, the quick launcher, the app grid, the lock screen | The desktop environment itself | T193, T194 (waiting for the owner's choice); the launcher (D99: one panel with the app grid and the search, chosen on T219's prototype; T204 and T143 build it after brick 3); T205 (candidates in the canvas, waiting for the owner's choice); T203 (notification candidates shown) and T225 (the direction the owner asked for next: the controls and the notifications on black beside a cropped desktop; being made); T224 (the core apps' icons, which the dock, the app grid and the launcher show; asked for by the owner) | candidates started 2026-12-18 at the owner's request; a piece is built for real once brick 3 can host it |

Bricks 1 and 2 run together. Brick 4's command system does not depend on them and starts as soon as an agent is free. Brick 5's candidates are cheap and run beside the rest; building them waits for the owner's choices and for brick 3.

## Better bricks: only what the owner asked for directly

Text inputs with caret, selection and line at one height (T207); macOS's line heights for all text, as a switch to judge (T212); figures (T206); the faults at the edges of a view that pans both ways (T220); an animated lock screen background drawn by real GPU code (T223; it also gives the framework a view that an app's own GPU code draws, which wallpapers and the agent mode will want); a second scene after the owner saw the first, gold with the clock inside it, moving rays and a zoom through the grains at sign-in (T232); the volume overlay as a black pill that leaves the black bar like a liquid (T226); notifications and controls on black beside a cropped desktop (T225); the component structure's three open points (T161). Small, asked for by the owner on 2026-12-18, and landed between the bricks.

## Waiting

On the owner: T193 and T194 (which design), T177 (which controls to add), T165 (localization's choices), T161 (three open points), T041, T061, T135, and the verdicts on looks already shown (T146, T155, T185). On the base system: T209's VM, spec 34 landing, T210's quick loop.

Not started on purpose, because nothing builds on them yet: scrolling refinements (T080, T098, T134), list animations (T045), the software painter's gaps (T105, T156), the emoji font (T131), the remaining cursors (T160), the agent mode (T116), windows across monitors (T121, T122). The apps (`apps` area) are held for their own coordinator.

## Standing

The weekly reviews of performance and of the repository's organization (T123 is the first; its remaining stages are small), the weekly rebase of the renderer's fork (T042, due), the board watch, and answers to the base system's coordinator.

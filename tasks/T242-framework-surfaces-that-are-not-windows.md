---
id: T242
title: Framework: surfaces that are not windows (background, bars, overlays), and a window's app id
status: in-progress
owner: shell surfaces agent
area: kit
created: 2026-12-19
updated: 2026-12-19T04:54Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Brick 3 and 5 meet here. A kit app must be able to open a surface that is not a window: the desktop's background, a bar along an edge, a dock, an overlay, a banner. On Wayland that is a layer-shell surface (our renderer already has support for it underneath); on macOS, where the pieces are only prototyped in the canvas, there is nothing to open. What a developer writes names no protocol and nothing of the renderer: the kind of surface, the edges it is attached to, the space it reserves, whether it takes the keyboard. Also here, because it is the same code (T238): a window carries its app's id on Wayland.

## Choice

A small naming choice that will be hard to change later: every app gets an id in reverse-domain form (the dock, the window switcher, desktop files and Flatpak all identify an app by it), and our own apps and services need one prefix. The base system's account service already calls itself io.rouge.Accounts. Which prefix should everything of ours use? Flatpak's convention is a domain the project controls; if there is one I should use, write it in the note.

1. io.rouge (what the account service already uses)
2. A domain the project holds: I'll write it in the note
3. io.github.rougeos (the GitHub organization's)

## Done when

- [ ] A written proposal of the interface (TSX and the Rust side), read by the coordinator before it is built: the kinds, the props, what happens on a platform or compositor without it.
- [ ] Built: a kit app opens a background surface, a bar with a reserved edge and an overlay; checked on Linux in the workflow against a compositor that offers layer-shell; a window's app id is set from the app's declaration and read back in a check.
- [ ] The first shell piece: a small kit app that draws the desktop's background (a wallpaper from a file, or a color), run under our compositor on the dev image in a VM with the canvas's window over it (with T241); pictures read by the coordinator.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:45Z started
- 2026-12-19T04:50Z Read the framework's window path (a window is opened before the app's script runs, from launch options and KIT_TITLE; no app id is declared anywhere today), the fork's layer-shell overlays at the pinned commit, our compositor's README and spec 02's design of shell processes, and the CI session (sway headless). Writing the stage 1 proposal.
- 2026-12-19T04:52Z Stage 1 proposal written and pushed (adf4ef74 on kit/t242): kit/docs/proposals/shell-surfaces.md. Recommends a Surface element at the top of the tree of an app declared without a window (several per app allowed; one shell piece per process by convention), sizes from the compositor on stretched axes and from layout otherwise, exit 69 where surfaces are not offered (no fallback window), the app id declared once in package.json / Cargo.toml metadata, reverse-DNS. The renderer has layer surfaces with layers, edges, exclusive zones, keyboard policies and pass-through, and honours WAYLAND_SOCKET through winit; it lacks a way to refuse its fallback windows, a CPU painter for surfaces on Linux, and popups from a surface. CI: sway headless already offers the protocol; our compositor's build would add about a minute. Stopped for the coordinator's reading.
- 2026-12-19T04:52Z blocked: Waiting on the coordinator's reading of the stage 1 proposal
- 2026-12-19T04:53Z unblocked
- 2026-12-19T04:53Z Coordinator accepted the model; rulings: ShellSurface (kind shell_surface), namespace one constant (io.rouge for now), exit 69 documented, the fallback-refusing patch proposal now, WAYLAND_SOCKET proven first, checks under sway. Starting with the WAYLAND_SOCKET proof.
- 2026-12-19T04:53Z The coordinator read the proposal (kit/docs/proposals/shell-surfaces.md on kit/t242) and accepted the model: a ShellSurface element (not 'Surface': a 'surface' kind already exists for the web view) at the top of a windowless app; props level, edge, align, offset, isSpaceReserved, keyboard, pointer, display, onClose; no size prop; one shell piece per process; where surfaces cannot be had the app exits 69 with a reason and never opens a window in their place; an app's id declared once and reverse-DNS, its namespace one constant ('io.rouge' until the owner answers). The renderer lacks a way to refuse its fallbacks (a patch for the coordinator to apply to the fork), a CPU painter for surfaces on Linux (measured first, fixed before the shell's speed is judged) and popups from a surface (before the menu bar). Stage 2 (build, with checks under the headless compositor the workflow already uses) started.
- 2026-12-19T04:53Z asked: A small naming choice that will be hard to change later: every app gets an id in reverse-domain form (the dock, the window switcher, desktop files and Flatpak all identify an app by it), and our own apps and services need one prefix. The base system's account service already calls itself io.rouge.Accounts. Which prefix should everything of ours use? Flatpak's convention is a domain the project controls; if there is one I should use, write it in the note. (1: io.rouge (what the account service already uses); 2: A domain the project holds: I'll write it in the note; 3: io.github.rougeos (the GitHub organization's))
- 2026-12-19T04:54Z WAYLAND_SOCKET proven (remote run 20261219-045327-73da, headless sway): the components test app started with only WAYLAND_SOCKET set (kit/tests/lib/wayland_socket.py hands it a connected descriptor; no WAYLAND_DISPLAY), its window listed by sway at 1000x760 and visible, 4 frames drawn, first frame 37 ms after launch. Its app_id is empty today, as expected. No renderer patch needed for this.

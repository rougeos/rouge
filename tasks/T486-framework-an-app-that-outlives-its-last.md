---
id: T486
title: Framework: an app that outlives its last window, and a launch that reaches the running app
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:46Z
---

## Goal

The apps' coordinator, 2026-12-22, starting Files (T117, with T483 a watched folder cache, T484 a real window, T485 the first frame when no window is open): it needs a lifetime for the cache that survives the last window's close, and a safe path to launch an app or bring a running one back.

Behind it is the owner's requirement for Files (2026-12-16): "As much as possible we should aim for instant load time when opening a folder. [...] This should also be the case when no Files window are visible, so that opening a window is always INSTANT." And, the same day: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."

Today the framework has neither. Closing an app's last window ends its process, after its closing handlers (T432). Starting an app a second time starts a second process. Nothing lets a running app be asked to open a window.

This task is the design first, then the smallest build the Files work can stand on.

## Done when

- [x] A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- [ ] What it asks of the compositor, the session and the base system, said to their coordinators as tasks.
- [ ] The smallest build, agreed with the apps' coordinator: an app of ours that keeps its process and its state after its last window closes, and a second launch that opens a window in it, with behaviour checks; measured: the time from the launch to the first frame, warm against cold.
- [ ] kit/docs/changes.md and kit/docs/app-structure.md say how an app uses it; read by the coordinator on a run; on main.

## Log

- 2026-12-22T13:22Z started
- 2026-12-22T13:28Z Read the renderer at the pinned commit: it already has what a kept app needs.
  - App::keep_running (closing the window keeps the process and loop), windowless, release_gpu_when_closed (the GPU device and renderer released on close).
  - AppHandle::open, show, hide, activate(token): reopen a window later, with an activation token.
  - single_instance(id): a Unix socket in the runtime folder plus org.freedesktop.Application on the session bus; on_reopen, on_open_files, on_open_url.
  - open_shared_window: a second native window sharing the app's state.
  - Kit uses none of these for app windows today (only windowless for shell pieces).
  - Apps coordinator's order for Files: (a) kept process and cache, reopened by a launch; (c) open a given folder; (b) several windows; (d) started at login. New Window may launch another process at first.
  - Measuring on the remote machine (run 20261222-132831-0e20): idle memory open, closed-and-kept and closed-with-GPU-released; reopen to first frame against a cold start; a helper Node process with a cache as the floor.
- 2026-12-22T13:30Z Waiting for a slot on the remote machine (two runs ahead of mine at 13:35Z); writing the design meanwhile.
- 2026-12-22T13:36Z Measured (run 20261222-132831-0e20, the demo at 800x600, CPU painter / shipped, both drawing on the CPU in the container):
  - Open and idle: 88 / 92 MB private dirty.
  - Last window closed, process kept: 87 / 91 MB private dirty; hiding the window frees 1 to 3 MB. Releasing the GPU on close: no difference on this path.
  - Reopen in the kept process, request to first frame drawn: 1.3 to 5.9 ms.
  - Cold start, spawn to the first-frame event: median 53 / 70 ms (warm disk cache).
  - A Node helper holding 10,000 cached entries and 100 watches: 77 MB PSS, 35 MB private dirty.
  - Direction sent to the kit coordinator: keep the whole process, release what can be released on close; launches through the freedesktop D-Bus application interface, started on demand by the session; focus by activation tokens.
- 2026-12-22T13:40Z Second run (20261222-133655-5409, the demo, CPU painter):
  - Cold start in the container, spawn to the first frame with content: median 63 ms (58 to 74); the first frame the renderer draws, before the app's tree, at 32 ms.
  - Kept with no window: 88 MB private dirty, of it 78 MB anonymous mappings, which are the C library's per-thread arenas. malloc_trim gives back nothing.
  - The same with MALLOC_ARENA_MAX=2: 36.6 MB open, 35.5 MB closed: as small as a bare Node helper holding 10,000 cached entries (35 MB). Reopen 1.7 to 3.6 ms.
  - The probe's two commits are reverted on the branch (06d7c0b5); its raw results stay in the worktree's build folder.
- 2026-12-22T13:43Z The design is on the branch: kit/docs/proposals/app-lifetime.md at 80d08393, indexed in kit/docs/README.md.
  - Recommends: kit.runsWithoutWindow in the declaration; the whole process kept with the window's drawing parts released and two allocator arenas; one window reopened for the smallest build, several windows the next brick.
  - Launches over the freedesktop application interface, served by the renderer, started on demand through a D-Bus service file and a user unit; onLaunch in @rouge-kit/react; sandboxed callers refused; restore-by-key reserved for T426.
  - Focus by xdg-activation tokens minted by the compositor; a window without one opens without the keyboard and asks for attention.
  - Tasks proposed for the compositor (2) and the OS (session 4, base system 3); six questions for the owner.
  - Correction to the first figures: without a cache, the kept process is 35.5 MB private with two arenas against 17.0 MB for Node alone (88 MB without them).
- 2026-12-22T13:43Z checked: A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- 2026-12-22T13:46Z checked: A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- 2026-12-22T13:46Z The design is on main (1b3768af): kit/docs/proposals/app-lifetime.md, read by the coordinator (its summary, who may stay alive, what the measurements point to, several windows, who can call a resident app, focus, and the owner's questions).
  - The agent corrected its first figures: like for like, a kept process with no window and no cache holds 35.5 MB private when started with two allocator arenas (88 MB without), against 17.0 MB for a bare helper; a cache of 10,000 entries adds about 18 MB to either. So keeping the whole process costs about 18 MB, not 55. Reopening a window: 1.3 to 5.9 ms. All measured in a container on the remote machine, drawing on the CPU; nothing on a GPU or on the image yet.
  - Its six questions go to the owner in one question, each with the coordinator's lean.

---
id: T2924
title: Kit tooling: headless offscreen screenshot and animation capture on macOS (no focus-stealing windows)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
---

## Goal

Provide a headless / offscreen macOS capture tool (or CLI mode) for rendering Kit apps and animations to PNG screenshots / filmstrips at a requested pace without opening any visible window, appearing in the Dock, or stealing focus on the owner's Mac.

Owner, 2026-12-31:

There's an agent opening a small window to test an animation. That window takes focus. Can we have a headless process that does the same and takes screenshots at the requested pace or something (whichever API is most convenient) so that agents don't need to open windows for this?

Measured on the owner's Mac: agents running 'node kit/packages/cli/node/cli.mjs start --bundle ...' (e.g., t2915-pill-border, t2753-material) open real macOS AppKit windows that steal keyboard focus and sometimes linger as orphaned ppid=1 processes.

Design and build a headless offscreen capture runner/API (using offscreen Metal/software rendering with NSApplicationActivationPolicyProhibited / no window creation, supporting single snapshots and paced/virtual-clock animation frame sequences or strips, plus optional synthetic input events like hover/press/drag) and enforce in subagent briefs that agents never open visible windows on the owner's Mac.

## Done when

- [x] Add a headless offscreen capture mode/tool in kit/ that renders a bundle/canvas entry at a requested size, scale, and frame pace (or virtual-clock timestamps) to PNG frames/strip without opening a visible window, Dock icon, or stealing focus on macOS.
- [ ] Document the tool and update Kit/Apps subagent instructions so agents always use the headless capture tool (or hosted Linux capture) and never launch visible GUI windows on the owner's Mac.
- [x] Verify on macOS that capturing an animated entry steals zero focus, creates zero visible windows, leaves zero orphan processes, and produces accurate frames.

## Log

- 2026-12-31T10:08Z assigned: t2924-offscreen-film
- 2026-12-31T10:08Z The window came from an agent of the kit coordinator (T2915), against the rule in its brief. It is stopped and nothing of it runs any more. Every running agent of the kit has been told, and the rule now stands with the commands it forbids in what each agent reads first. Being built: our own start command refuses to open a window on a Mac when an agent calls it, and a tool that takes pictures of a movement at a wanted pace with no window.
- 2026-12-31T10:13Z started
- 2026-12-31T10:13Z First piece is pushed (fdd72a2e7c): on a Mac, a start by an agent now opens no window and says in one line what to use instead.
  - The Tasks app's Open Preview still opens. A test machine or a runner has a mark of its own.
  - Found: passing --scale 2 to start does not draw off screen, it opens a real window. Only the snapshot command's way draws off screen.
  - Next: the tool that takes pictures of a movement.
- 2026-12-31T10:56Z The film tool works on Linux: every frame exactly where its time says, two runs the same pictures, nothing left after a kill.
  - It draws on the renderer's off-screen host: a Linux window drawn by the software painter goes by real time and ignores the tool's clock.
  - Now running it on a hosted Mac, with the front app, windows and Dock watched.
- 2026-12-31T11:08Z The film tool is ready on its branch (3891e68239).
  - On a hosted Mac (15.8.3): the front app, the windows and the Dock were the same during and after a run, nothing was left running (also after an error or a kill), and every frame was where its time says.
  - 600 ms of film at 2x, 37 pictures: 1.2 s of filming, 3.1 s in all for the small test entry.
  - Left for the coordinator: the sentence for AGENTS.md, a full CI run, landing.
- 2026-12-31T11:08Z checked: Add a headless offscreen capture mode/tool in kit/ that renders a bundle/canvas entry at a requested size, scale, and frame pace (or virtual-clock timestamps) to PNG frames/strip without opening a visible window, Dock icon, or stealing focus on macOS.
- 2026-12-31T11:08Z checked: Verify on macOS that capturing an animated entry steals zero focus, creates zero visible windows, leaves zero orphan processes, and produces accurate frames.
- 2026-12-31T11:23Z Read by the coordinator and joined to the 86th build, with the rule in AGENTS.md. Left: the build's whole runs.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: a last look at the agents' instructions.

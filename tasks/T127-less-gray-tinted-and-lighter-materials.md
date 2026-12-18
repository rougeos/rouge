---
id: T127
title: Less gray: tinted and lighter materials, an accent selection, stronger window shadows in dark mode
status: in-progress
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T03:25Z
---

## Goal

The owner, 2026-12-18: "The general visuals, even with the transparency, is too gray. Everything is gray. We need to find solutions so the general look is less gray. So, I think the translucent options, we need another option that maybe adds a little bit of a tint or something. But right now, everything is gray, gray, gray. We need to find ways to make it look less gray, maybe with lighter transparency or something that's closer to white. But there's too much gray, and maybe we will change as well the selected state for items in a table so that there's less gray. Maybe we could try where the selected state in the table is the accent color with some white text or something like that." "In dark mode for the windows on the desktop, the shadows are not strong enough. Make sure to take some inspiration from the macOS windows in that case." The gray is found first (which surfaces, fills, lines and text tones make the picture gray, measured), then options are shown in the canvas as switches for the owner to choose; the shadow is a direct request.

## Done when

- [ ] Each point made, with a check or a picture that holds it
- [ ] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:04Z started
- 2026-12-18T02:22Z Branch kit/t127 from origin/main (5acd627). Measured the gray on main's pictures (new tool kit/packages/components/test/gray.mjs, per surface: share, mean, Oklch L/C, share of mid-gray pixels). Light desktop, chrome A: Files chrome #ccd1d4 (L 0.86, C 0.017, 18% of the windows), Messages chrome #c9c8c5 (24%, 83% gray pixels); opaque prototypes: chrome #e7e7e7 (29-36% of the window), sidebar selection #cacaca, search field #dbdbdb, view control #dddddd, all C 0. Dark A: chrome #4d4b48-#596267 (L 0.41-0.49), a mid gray lighter than a dark macOS window. Building: material options D-G, selection looks (accent-ink, tint) through a context, dark window shadows.
- 2026-12-18T02:22Z Waiting on a build-machine slot for snapshots (all three heavy slots held by other agents' builds, about 5 minutes so far).
- 2026-12-18T02:33Z Options in place (defaults unchanged): window materials D (lighter), E (backdrop's color), F (accent tint), G (white wash, vivid) beside Today/A/B/C, each with its legibility in the canvas; selection switches (Today, Gray, Accent with the ink of higher contrast, Tint; the sidebar separate) on the desktop example, Files and Messages, through a context read by Table, List and Sidebar; tokens accent-ink and accent-tint; selected-row contrast test passes for every accent (tint rows take primary ink for secondary text). Dark window shadow made the default: outline 1px black 60%, contact 0 2 6 black 40%, ambient 0 24 72 black 60% (inactive 50%, 0 1 3 30%, 0 12 36 42%); measured 12 pt under the edge on a #1e1e1e backdrop 11 levels darker (before 8), on a mid gray 41 (before 26.5); light identical to before. New picture check shadows-window.mjs passes at scale 1 and 2.
- 2026-12-18T02:38Z Committed d69922c on kit/t127 and pushed; prototypes behaviour passed on the build machine (looks.defaults, looks.material-switches, looks.selection-switches, looks.sidebar-switches, and every existing check); the workflow run is next. Pictures under build/t127/ (after/, before/, shots/, proposals/).
- 2026-12-18T02:42Z Frame cost of the dark shadow (window_drag.py --dark, CPU painter, build machine loaded by other agents, load 4.4 to 9.6): frame encode median per run, new shadow 133, 175, 178, 165, 105, 119 ms; old shadow 129, 132, 132, 133, 109, 109 ms (the last three pairs interleaved: 165/133, 105/109, 119/109). Update 2.8 to 4.9 ms either way. Not settled under this load: at most about 10 to 15% more per frame while dragging in dark, possibly nothing; worth a rerun on a quiet machine. Light is unchanged by construction (same classes).
- 2026-12-18T02:58Z Run 50211000255 (d69922c): 15 of 17 jobs passed (build, unit, behaviour 1-3, conformance, macOS, both arches); pictures failed on both: the table selection compare overflowed its stage, and (seen locally after) a sidebar row action on the Tint fill read as an uneven ring by checks.mjs, the tint being within its colour tolerance of the ring. Fixed in 8351567 (stage size; checks.mjs skips the ring measure on a control whose inside is the ring's colour) and pushed.
- 2026-12-18T03:24Z Run 50213546554 on 8351567 passed: all 17 jobs green (build, unit, pictures, conformance, behaviour 1-3 on arm64 and x86_64, the shard check, macOS). arm64 build took 13m02s against 5m02s in the run before (x86_64 6m13s): worth a look by the coordinator. Work finished from my side; nothing marked done. Ranking and open points in the report.
- 2026-12-18T03:25Z Coordinator: read run 50213546554 on kit/t127 (passed) and the change to the picture check (accepted: a borderless control lying on a fill of the ring's own blend is not measured as a ring). Looked at the selection compare (light) and the dark shadows before and after: the new dark shadow is clearly stronger, active and inactive, on dark and mid-gray grounds. Not landed yet: it conflicts with T133's switches in the desktop example (three files); the agent merges main, makes the rows of switches keep each other's choices, fixes Messages' white-on-yellow selected row (1.9:1, a contrast bug) with the chosen ink, and makes the lighter-chrome proposal something the owner can open. Then a run on the merged tree.

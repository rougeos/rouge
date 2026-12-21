---
id: T344
title: Desktop: system overlays with the now-playing motion, instead of the liquid pills (prototype)
status: done
owner: now-playing agent
area: kit
created: 2026-12-21
updated: 2026-12-21T16:23Z
preview: canvas kit/t344-overlays-motion: Desktop: overlay with the now-playing motion (compare)
---

## Goal

The owner, 2026-12-21T12:01Z, when declaring the now-playing indicator's design right (T313):

"Let's also have an agent try a version of the system overlays using this same animation instead of the liquid pills."

The system overlays are what shows a change of volume, brightness and the like (T194); today's candidates come out of the black bar as a liquid pill.

To try: the same overlays growing out of the bar with the now-playing panel's motion as the owner settled it (a spring of 0.3 s with bounce 0.15, content cross-fading with 50% overlap, the content inside the shape at all times), in the bar and around a notch.

A design round with the owner in the focused canvas: the liquid pills stay as they are beside it, to compare. Nothing is verified or landed before the owner says the design is right.

## Thread

- 2026-12-21T12:09Z agent, iteration 1: Iteration 1: the volume and brightness overlay with the now-playing motion, instead of the liquid pill.
  - The same black pill as the liquid one (232 by 44 pt, 8 pt under the bar) with the icon and the level.
  - The motion is the now-playing panel's as you settled it: a spring of 0.3 s with a bounce of 0.15.
  - The pill starts hidden inside the bar (black on black) and grows to its place.
  - Its content is inside it the whole way, and fades in with a blur from 0.1 s over 0.2 s.
  - Going back, the content fades first and the pill shrinks into the bar.
  - Two screens at once: the black bar at 1440 pt, and a 14-inch laptop at 1512 pt where the pill grows out of the notch.
  - Switches:
  - Overlay: the now-playing motion, or the liquid pill (unchanged) to compare in the same place.
  - Start in the bar: from a pill of its own width (default, like the panel starting around the item) or from a dot that widens as it comes out.
  - The spring's time and bounce.
  - Unchanged from the liquid pill: it stays 1.5 s after the last change, a change while it is out updates it in place, it is a status and never takes the focus.
  - The second entry, "... in stills", shows moments of the motion out and back, in the bar and around the notch.
  - your turn: press Volume Up and Brightness Up on both screens. Do you prefer this to the liquid pill, and which start in the bar reads better?
- 2026-12-21T12:14Z owner: Let's have it grow from a smaller size, as if it was growing from just the icon.
  - Also, when going from volume to brightness while the pill is open, let's use the standard crossblurfade control.
- 2026-12-21T12:14Z agent, state: seen
- 2026-12-21T12:16Z agent, iteration 2: Iteration 2, after your note of 12:14.
  - It grows from just the icon now:
  - The pill starts as a small circle around the icon, in the middle of the bar (or of the notch), hidden in the black.
  - The icon keeps its size and starts at the circle's middle; as the pill widens it moves to its place at the start and the level shows.
  - "From its width", the first version, stays on the Overlay row's switch.
  - Going from volume to brightness while the pill is out, its content changes with the standard CrossFade, as the library ships it (a blur fade, 250 ms). A new volume or brightness level still updates in place.
  - The stills entry shows the icon start out and back, in the bar and around the notch, with the first version under it.
  - your turn: does growing from the icon read right, and how does Volume Up then Brightness Up feel while it is out?
- 2026-12-21T12:20Z owner: Let's not start from something this small. Maybe something that's 50% of the size?
- 2026-12-21T12:20Z agent, state: seen
- 2026-12-21T12:21Z agent, iteration 3: Iteration 3, after your note of 12:20.
  - It now starts at half its size: a pill of 116 by 22 pt in the middle of the bar (or of the notch), hidden in the black.
  - Its content starts at half size too and grows with it, as the now-playing panel's content grows from the item.
  - The switch keeps the two earlier starts to compare: From the icon (iteration 2) and From its width (iteration 1).
  - Volume to brightness while out still uses the standard CrossFade.
  - your turn: is half the size right, or should it start bigger or smaller?
- 2026-12-21T12:22Z owner: That's pretty good! Let's go with this for now. I'm not fully satisfied with the shape of the pill though, the rounded corners are still too sharp (nor enough curvature continuity), and they could be a little more elongated.
- 2026-12-21T12:22Z agent, state: seen
- 2026-12-21T12:23Z agent, state: The motion is kept as it is. The smoother, longer pill end needs a change in our renderer, which I have passed to the coordinator; back here when it is decided.

## Done when

- [x] A canvas entry shows the volume and brightness overlays with the now-playing motion, beside the liquid pills, in the bar and around a notch; previewed from this task
- [x] The owner has said which they prefer, or what to change; their words are in the log
- [x] After the owner's word: checks, the workflow run, landed

## Log

- 2026-12-21T12:09Z started
- 2026-12-21T12:09Z preview: canvas kit/t344-overlays-motion: Desktop: overlay with the now-playing motion (compare)
- 2026-12-21T12:09Z Iteration 1 built on kit/t344-overlays-motion (f380e533, from T313's head 284def50; pushed with [skip ci]):
  - New component GrownOverlay (desktop/grownOverlay.tsx): the volume and brightness pill (the liquid pill's size, 232 by 44, 8 pt under the bar) grown with the now-playing motion.
  - The motion is shared, not copied: NowPlayingExpanded's shape, stages and fades moved into desktop/nowPlayingGrowth.tsx, used by both the now-playing panel and the overlay. The now-playing entries render identically before and after (all eight pictures and the four trees byte for byte).
  - Entries: "Desktop: overlay with the now-playing motion (compare)" (the bar at 1440 and a notch screen at 1512, change buttons, a switch to draw the liquid pill instead, start in the bar from its own width or a dot, the spring's time and bounce) and "..., in stills (compare)".
  - The liquid pill's files and entries are untouched.
  - Type check clean; both entries rendered off-screen at scale 1 and 2, light and dark, none failed.
- 2026-12-21T12:14Z Owner, 2026-12-21 12:14Z, in the thread:
  - "Let's have it grow from a smaller size, as if it was growing from just the icon."
  - "Also, when going from volume to brightness while the pill is open, let's use the standard crossblurfade control."
- 2026-12-21T12:16Z Iteration 2 (b/ ec4dd487), after the owner's 12:14Z note:
  - Grows from the icon by default: the start is a circle the bar's height around the icon, in the middle of the bar or the notch; the content keeps its size, the icon at the circle's middle, and moves to its place as the pill widens (NowPlayingGrowth's new startAnchor; the panel still scales from the item, its pictures and trees byte for byte as before).
  - Volume to brightness while out: the content is in the library's CrossFade as it ships, keyed by the kind; a new level of the same kind updates in place.
  - From its width stays on the switch; the stills show the icon start in the bar and around the notch, out and back, and the width start for comparison.
  - Type check clean; both entries rendered at scale 2, light and dark, none failed.
- 2026-12-21T12:20Z Owner, 2026-12-21 12:20Z, in the thread:
  - "Let's not start from something this small. Maybe something that's 50% of the size?"
- 2026-12-21T12:21Z Iteration 3 (local and pushed 6d2d516f), after the owner's 12:20Z note:
  - Default start: the pill itself at half its size, 116 by 22 pt, centered in the bar (or the notch), its content at half size growing with it (as the panel's content grows from the item).
  - The switch keeps From the icon (iteration 2) and From its width (iteration 1); CrossFade on a change of kind as in iteration 2.
  - Type check clean; both entries rendered at scale 2, light and dark, none failed.
- 2026-12-21T12:22Z Owner, 2026-12-21 12:22Z, in the thread:
  - "That's pretty good! Let's go with this for now. I'm not fully satisfied with the shape of the pill though, the rounded corners are still too sharp (nor enough curvature continuity), and they could be a little more elongated."
- 2026-12-21T12:23Z The motion is settled for now at iteration 3 (6d2d516f): the now-playing motion, a spring of 0.3 s with a bounce of 0.15, from half the pill's size (116 by 22) with its content growing with it, CrossFade on a change of kind.
  - The pill's ends are not settled. They are rounded-full with corner-continuous, which the renderer draws as a superellipse of the half height (exponent 2.14) at each end. The owner wants them smoother and longer: an end whose curve reaches further along the straight edge than the half height. The framework has no such end today (a corner's run is never longer than its height, and nothing sets how smooth it is), so that is a renderer change on our fork; passed to the coordinator before any work-around, as the brief asks.
- 2026-12-21T12:25Z Coordinator's word on the pill's end: it is T347, another agent's (a renderer change with its own design round); T344 does not wait for it.
  - T344's motion is verified as settled at iteration 3: checks first, then the workflow, after T313 lands and main is merged in.
  - The volume-to-brightness check is written on what the owner saw (the content changes, the pill keeps its shape), not on CrossFade's waiting, which T342 may change.
- 2026-12-21T12:27Z Checks written (94517007, pushed with [skip ci]): a test app with the settled values and seven checks in the prototypes' behaviour tests.
  - go.hidden-at-first, go.announced (a status, "Volume, 63%"), go.focus-stays, go.not-focusable.
  - go.starts-at-half (116 by 22 in the middle of the bar), go.comes-to-rest (232 by 44, 8 pt under the bar, last step under half a point, nothing past rest by more than one).
  - go.content-moves-with-the-pill (the content's middle on the pill's in every drawn frame).
  - go.another-kind-keeps-the-pill (volume to brightness: the name changes, the pill stays at rest within half a point; written on what is seen, not on CrossFade's waiting).
  - go.leaves.
  - Running on the remote machine (20261221-122700-a721); the workflow waits for T313 to land.
- 2026-12-21T12:46Z Remote run of the prototypes' checks on 94517007: all 9 new go checks and the 8 np checks pass, 0 failures.
  - go.starts-at-half: the first drawn shape [442, 3, 116, 22].
  - go.comes-to-rest: 26 moving frames, the last steps 0.09, 0.09, 0.06, 0.03, 0.03, 0.03 pt; at most 0.72 pt past rest; ends at [384, 36, 232, 44].
  - go.content-moves-with-the-pill: 37 frames, the middles at most 0.016 pt apart.
  - go.another-kind-keeps-the-pill: 33 frames during volume to brightness, the pill 0.0 pt off rest.
  - T313's fixes (the fade's variants one class a line, the live entries declared moving) come in when T313 lands and main is merged here; then the workflow.
- 2026-12-21T15:20Z T313 is on main (038c485a). main merged into T344: 269a0b3e.
  - T313 landed as one commit, so the shared files were merged against T344's own base (19efeb50); the result differs from main by T344's own changes only (compared, nothing else).
  - The two screens show strips through ScreenMask's viewport (2f2965bb), as T313's entries do.
  - Type check clean; pushed, the workflow run started 15:20Z.
  - To carry: if T342 removes CrossFade's interrupt mode, the overlay's CrossFade use is told what it becomes.
- 2026-12-21T15:47Z Run 50832557451 on 269a0b3e passed, every arm64 job. Ready to land; reported to the coordinator.
  - The 9 go checks pass in the workflow: last steps to rest 0.03 to 0.06 pt, at most 0.72 pt past rest; the content's middle within 0.016 pt of the pill's in 46 frames; volume to brightness leaves the pill 0.0 pt off rest.
  - The picture checks count 82 controls hidden by a declared viewport on the prototypes (T313's 20 plus 31 under each of T344's two strips).
  - The pill's end stays with T347.
- 2026-12-21T15:47Z Landed on main as 1a4bb9a1 (branch head 269a0b3e, run 50832557451 green on every arm64 job; the owner's word in the thread: 'That's pretty good! Let's go with this for now.'). The pill's ends, which the owner asked to be longer and smoother in the same message, are T347's.
- 2026-12-21T15:47Z On main as 1a4bb9a1 (the coordinator's landing of 269a0b3e). My leftover build folders in my worktree removed.
- 2026-12-21T16:23Z checked: A canvas entry shows the volume and brightness overlays with the now-playing motion, beside the liquid pills, in the bar and around a notch; previewed from this task
- 2026-12-21T16:23Z checked: The owner has said which they prefer, or what to change; their words are in the log
- 2026-12-21T16:23Z checked: After the owner's word: checks, the workflow run, landed
- 2026-12-21T16:23Z done

## Result

The volume and brightness overlays grow out of the black bar with the now-playing motion. Landed as 1a4bb9a1 after the owner's word; the pill's ends are T347's.

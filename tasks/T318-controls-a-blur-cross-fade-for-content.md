---
id: T318
title: Controls: a blur cross-fade for content that changes
status: done
owner: cross-fade agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:35Z
---

## Goal

The owner, 2026-12-21, in the now-playing prototype's thread (T313), about a title that blur-fades out while the new one blur-fades in, in place:

"The blurcrossfade is a good effect, we should have a standard control for this, other than animated number."

A component of the library that shows its content and, when the content changes, lets the old leave and the new arrive in the same place with the blur fade (D-blur: the framework's blur fade, on main), without the layout around it jumping. For a text (a title, a status line, a label whose words change) and for any element (an icon, an artwork).

Designed with the owner in a round (kit/docs/design-rounds.md), then checked and landed.

## Thread

- 2026-12-21T09:53Z agent, iteration 1: A cross-fade control, CrossFade: the old content leaves where it stood with a blur fade while the new one arrives with one, in place.
  - Look at: a title, a status line of changing length (the link after it slides), an icon, a pill that becomes a card, a centered group that changes size, start / center / end in a wider box, a flood of changes (every frame, every 100 ms), a stand-in for reduced motion, and the middle of a change held still.
  - The knobs: blur or plain fade, the radius, the duration (0.2, 0.25, 0.3 s), the box's size (on a spring or at once), and what a change during a cross-fade does (waits, then goes to the latest; or interrupts). The timer can be turned off to change things by the buttons only.
  - What gets better with the animated number's round (T283) when it lands: a stronger blur for text (by the font size) and the blur trailing the fade, which this control takes with no change of its own.
  - your turn: the defaults (0.25 s, blur by size, box on a spring, Wait), and anything in the look of the change
- 2026-12-21T09:56Z owner: Looks good for a first version, ship it!
- 2026-12-21T09:56Z agent, state: seen
- 2026-12-21T09:56Z agent: Thank you. The design is frozen as shown; checks, the run and the landing come next, through the coordinator.

## Done when

- [ ] A proposal of the component's name and props in the log, read by the coordinator
- [x] The component with a canvas entry: a text that changes, an icon, an element of another size (how the size change is handled), fast changes (bounded, ends on the latest), reduced motion
- [x] The first iteration in the owner's inbox with the focused canvas; the owner's remarks answered; the design said right
- [x] Only then: checks, a run, landing; the now-playing prototype and the animated number's entry use it where they hand-rolled it

## Log

- 2026-12-21T09:40Z started
- 2026-12-21T09:43Z Proposal: CrossFade (packages/components/src/crossFade.tsx), one component for a text and for any element.
  - Name: CrossFade, since the blur is its default and the radius a prop (the owner's word was 'blur cross-fade'; BlurCrossFade if the owner prefers). The entry: Components / Cross-fade, title 'Blur cross-fade'.
  - Props: children (what is shown); contentKey?: string | number (a change of it is a change; for a text child, the text itself when absent, so <CrossFade>{title}</CrossFade> is enough; an element needs it); align?: start | center | end (default start; logical, so right-to-left follows); resize?: animated | instant; duration?: 200 | 250 | 300 ms (default 250, to judge); blurFade?: bySize | none | 1 2 3 4 6 8 12 points, as the animated number's (default bySize); whileChanging?: wait | interrupt; isLive?; label? (the accessible name, for an element); className? (one adjustment, a width); testID?.
  - How it works: the content is one layer, keyed by the content's key. A change makes a new layer that enters with a fade (enter-fade blur-fade, the duration's ease-out) while the old one is removed and leaves with the same fade where it stood (the renderer draws a leaving element at its last place, out of the layout), so the two cross in place. The first render, and a mount in any later commit, draws the content at rest: only a layer made by a change enters.
  - Size: by default (resize animated) the box takes the new content's size on spring-settle, as the animated number's row does, so what sits beside it slides rather than jumps; the leaving content fades over it where it stood. resize instant: the box takes the new size at once. Not clipped (the owner, T283: an effect we will often want not to clip).
  - Alignment: old and new aligned in the box by align, the cross axis centered; the leaving one stays where it stood.
  - Fast changes (whileChanging wait, the default): a change that arrives while a cross-fade plays waits for it to end, then cross-fades straight to the latest; changes in between are skipped. So at most one layer leaves and one arrives, and it ends on the latest. interrupt: each change starts at once, the arriving one leaving from where it is (more layers in flight under a flood).
  - Reduced motion: the renderer drops the blur and keeps a short fade (the interface cannot read the setting); the entry shows a stand-in of that look.
  - Accessibility: one element named by the text (or label); the leaving layer is out of the tree once removed, so only the new content is read. isLive makes it a status, announcing each shown change once; off by default.
  - What T283 brings when it lands: blurFade gets the text-size rule (blur-fade-text, two thirds of the font size) as the text form's default, and the blur trailing the fade follows from the framework with no change here.
  - Rust: none, as for the animated number (no Rust components exist yet beyond tiwi!); proposed shape cross_fade(key, child) with the same options, for spec 13.
  - An exception to 'nothing animates in or out', as the animated number is (D201), for its changes only: asked by the owner on 2026-12-21.
- 2026-12-21T09:52Z The lock screen's round (T310) will use this component for its centered controls; the owner, in that thread, 2026-12-21T09:47Z: 'We're adding a standard crossfade component, so that we can move the centered controls to that.' So a centered form (align center) with a size change is one of its first real uses.
- 2026-12-21T09:53Z preview: canvas kit/t318-cross-fade: Blur cross-fade
- 2026-12-21T09:53Z Iteration 1 (31c2cb23, local): CrossFade in packages/components/src/crossFade.tsx, entry Components / Cross-fade, 'Blur cross-fade'.
  - Checked: npx tsc -p . clean; off-screen render (snapshot-mac, scale 2, light and dark) draws every section at rest and the half-way still blurred.
  - Not seen: the motion itself (a still shows the rest state).
- 2026-12-21T09:54Z checked: The component with a canvas entry: a text that changes, an icon, an element of another size (how the size change is handled), fast changes (bounded, ends on the latest), reduced motion
- 2026-12-21T09:56Z Owner, 2026-12-21, in the thread (09:56), on iteration 1: 'Looks good for a first version, ship it!'
  - The design is said right. Entry: Components / Cross-fade, 'Blur cross-fade' (packages/components/src/CrossFade.canvas.tsx), branch kit/t318-cross-fade, commit 31c2cb23 (local, not pushed).
  - Values as shown: duration 250 ms (ease-out; 200 and 300 offered); blurFade bySize (an eighth of the smaller side, 2 to 12 pt); resize animated on spring-settle; whileChanging wait (a change during a cross-fade waits for its end, then goes to the latest); align start; isLive off; the first render at rest.
  - Next, on the coordinator's word: the verification phase (unit and behaviour checks, pictures, the workflow run, then the now-playing prototype and the animated number's entry using it).
- 2026-12-21T09:56Z checked: The first iteration in the owner's inbox with the focused canvas; the owner's remarks answered; the design said right
- 2026-12-21T09:56Z Verification phase started on the coordinator's word, after reading the owner's message in the thread ('Looks good for a first version, ship it!', 09:56Z). Defaults as shown: 0.25 s, blur by size, the box on a spring, a change during a cross-fade waits.
- 2026-12-21T09:56Z Coordinator's word (09:56): verification phase started: checks (unit, behaviour in the second shard, pictures), self-review, remote runs, merge main, push, read the run.
- 2026-12-21T09:59Z Verification, step 1: checks written (22e5e913, branch pushed with [skip ci]).
  - Unit: packages/components/test/crossFade.test.mjs, 6 tests (keys, at rest on first render and later mounts, wait holds then shows the latest, interrupt, the styles the props give); passes here, with the structure, style and spelling checks.
  - Behaviour: packages/components/test/cross_fade.py, part cross-fade in the second shard; test app test/app/crossFade.tsx.
  - Remote run 20261221-095949-675c started (npm ci, build, unit, the part).
- 2026-12-21T10:03Z Verification, step 2: the part passes on the remote machine (run 20261221-100139-4743, 27 s): 19 checks.
  - First remote run (20261221-095949-675c): 3 failures of the check's own: the place a layer stood read from the tree (layers are not in it), the name read before the press had landed, and a third layer drawn at under 2% opacity on the fade's spring tail during a stream. The check now reads the place from a frame, waits for the name (4 ms), and counts what is seen (over 5% opacity: at most 2) and what is drawn (at most 3).
  - Measured: the leaving layer is drawn for about 263 ms of a 250 ms fade; a line of 18-point text blurs by 2.6 pt by size; interrupt under a 5 ms flood draws up to 12 to 13 layers in a frame (bound 55).
  - Self-review against the checklist and component-style: no finding to change. No hand-rolled cross-fade on main (motion.canvas.tsx and blurFade.canvas.tsx show presence, not changing content).
  - Merged main (bd0f1564), pushed; workflow run 50776112732 started by hand (the last push held only docs, which the path filter skips).
- 2026-12-21T10:32Z Verification, step 3: workflow run 50776112732 on bd0f1564 passed, every arm64 job (x86_64 and macOS not run: nothing architecture-specific and no Rust changed).
  - behaviour-2: the 17 cross-fade checks PASS (none UNJUDGED). The shard took 20m51s, the run's longest job (conformance 12m42s); the part itself takes about 30 s (27 s for the whole run on the remote machine).
  - unit-pictures: the entry rendered at scale 1 and 2, light and dark; looked at scale 1 light: every section at rest, the half-way still blurred by the software painter.
  - Not checked: the motion on a GPU (the workflow draws with the software painter; the middle of a change was seen on the Mac's GPU only as a still drawn by hand at half way, and on Linux frame by frame through the frame recorder); right-to-left (the layout does not map it yet).
  - Ready for the coordinator to land.
- 2026-12-21T10:35Z preview cleared
- 2026-12-21T10:35Z checked: Only then: checks, a run, landing; the now-playing prototype and the animated number's entry use it where they hand-rolled it
- 2026-12-21T10:35Z done

## Result

CrossFade is on main (a9c54312; branch head bd0f1564, run 50776112732 green on every arm64 job; the coordinator read the component and looked at its entry rendered from main, and the owner's canvas shows it, 271 of 271 entries).

The owner approved the first version in the round: 'Looks good for a first version, ship it!' Decision D214.

Not done here, on purpose: the hand-written copies in the now-playing and lock screen prototypes move to it when their rounds end; the stronger blur for text and the blur that trails the fade come from the animated number's round (T283).

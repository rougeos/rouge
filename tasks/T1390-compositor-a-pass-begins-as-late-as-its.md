---
id: T1390
title: Compositor: a pass begins as late as its own drawing allows, so that an app's answer is on the screen one refresh sooner
status: in-progress
owner: t1390-late-pass
area: kit
created: 2026-12-24
updated: 2026-12-24T19:31Z
parent: T820
---

## Goal

Our compositor draws at the refresh itself. An app that draws in answer to that refresh is a moment too late for the pass and waits for the next one, a whole refresh.

If the pass began later, as late as its own drawing time allows, the app's picture would be in it. It takes a refresh off every press, scroll and move that an app answers.

The risk is a pass that comes too late: it misses its refresh, and the person sees a stutter. So the time that a pass needs is measured as it goes, with room to spare, and one miss brings the early start back.

Found while looking at T1377, by reading. It is built after T1377's repair, which is the larger part of the wait.

The ideas come from public documentation and our own measurements; no code of another compositor is copied.

## Done when

- [ ] What a pass costs is measured on a hosted runner and on real graphics cards, and the page says how much time is left before the refresh
- [ ] An app that draws in answer to a refresh is on the screen at the next one, also beside a window that moves
- [ ] No refresh is missed for it: a long pass, a second one in a row and a slow computer are cases of the check, and the pass goes back to an early start when it was once too late
- [ ] Nothing is drawn or woken at rest that was not before

## Log

- 2026-12-24T18:08Z assigned: queued: a new agent, after T1377
- 2026-12-24T18:27Z started
- 2026-12-24T18:27Z Begun, while T1377 waits for the test PC and the renderer's next pin. The design, before it is built:
  - A refresh and a pass come apart. At the refresh the clients are told that they may draw, as now. The pass draws later: before the next refresh by the longest pass of the last seconds, the card's work included, and a margin.
  - At once as today: at rest, with no clock of the screen's, before a few passes are measured, and where passes take so long that no client could answer in what is left.
  - A picture that came one refresh too late for having waited sends every pass back to the early start, for a second at first and longer each time, and the margin grows.
  - The headless screen shows a frame the moment it is drawn, which no real one does. For the check it gets, on request, a refresh of its own: what is drawn is shown, and said to be shown, at the next one.
- 2026-12-24T18:31Z Handed on to a new agent, as the coordinator asked. Nothing is built and nothing is on a branch.
  - What the next one needs beyond the design is in the main checkout, build/t1390/handover.md: the places in the code, how to measure, the traps, and what to try first.
  - An unfinished draft that has never been compiled is beside it (draft.diff).
- 2026-12-24T18:33Z assigned: t1390-late-pass
- 2026-12-24T18:35Z started
- 2026-12-24T18:41Z Red seen: a headless screen with refreshes of its own, a client answering in 4 ms beside a moving window, shown 33.3 ms after its callback (180 of 180 frames), both renderers (gh-51645499608).
- 2026-12-24T19:24Z Kit coordinator: read the code and the last job. The pass's wait goes by the longest pass of ten seconds, and a program's first passes are long: on gles the wait is then shorter than the 4 ms the app needs. Sent to the agent as a guess to check with one number, with the question whether ten seconds is too long a memory on a real card.
- 2026-12-24T19:31Z Why the check stayed red with the pace in: the first passes of a program are long and were remembered for 10 s, so passes waited too short (gles: 8.7 ms remembered, 4.2 ms wait). Now the longest of the last 120 passes is not counted; spikes and the T609 table are being measured.

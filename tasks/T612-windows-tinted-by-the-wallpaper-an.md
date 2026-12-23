---
id: T612
title: Windows tinted by the wallpaper: an exploration for the material
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T04:54Z
waiting: the owner
preview: canvas kit/t612-wallpaper-tint: Wallpaper tint: choose; Wallpaper tint: the tones
---

## Goal

The owner, 2026-12-22, to the coordinator:

"have an agent explore the same \"tint windows with wallpaper\" option that macOS has. That would help make our window background material look less grey all the time"

An exploration, designed with the owner in the canvas before anything is verified (a design round):

- what macOS's option does, from its public documentation and from what can be seen from outside: where the tint's color comes from, which surfaces take it, how strong it is in light and in dark, what happens when a window moves or the wallpaper changes;
- candidates for our material (D226), in the desktop example of the canvas, over several wallpapers, light and dark: no tint (today), a tint from the wallpaper's overall color, a tint from the wallpaper under the window, each at a few strengths, on the window's chrome only and on chrome and content;
- with the blur behind windows on (T530) and off, since a tint must also work where the blur is not offered;
- what each candidate asks of the compositor and of the framework, and its cost per frame, said and not yet built.

Clean room: public documentation and behavior observed from outside only; no code, table or asset of another system.

## Thread

- 2026-12-23T04:17Z agent, iteration 1: Two entries, Lab/Materials. In "Wallpaper tint: choose", the panel at the top right switches the wallpaper (six), where the tint comes from, its strength, whether the content takes it, and Material or Opaque windows. Light and dark are the canvas's switch.
  - Try first: None, then Whole picture, then Under the window, at Medium, on Warm and on Gray, in dark then in light. Then pick Under the window and drag a window across the wallpaper: its chrome follows what is under it.
  - My pick: Whole picture, Medium, chrome only. The windows stop being grey over a coloured wallpaper and stay grey over a grey one, for one colour per screen and nothing to do while a window moves.
  - macOS (public sources): it takes the mean colour of the wallpaper under the window, mixed into the grey, and updates it as the window moves. It is shown as a dark-mode feature. Not published: how strong the mix is, how often it updates, and whether light is tinted on today's versions.
  - Caveat: the content tint here is a 3% wash laid over the card, so the card's text takes it too. The numbers in the note show it costs almost nothing. "The tones" entry shows every tone with its text contrast; no candidate breaks it.
  - Your turn.

## Done when

- [x] A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- [ ] Compare entries in the canvas: the candidates over several wallpapers, light and dark, with a strength control, looked at by the coordinator
- [ ] The owner says which candidate and strength are right, in the task's thread
- [ ] What the chosen one asks of the compositor and the framework, as tasks; nothing built before

## Log

- 2026-12-23T04:01Z Branch kit/t612-wallpaper-tint from origin/main (2aa9cba5b), in its own worktree under build/; npm ci done. Next: public research on the macOS option.
- 2026-12-23T04:14Z Research done, public sources only (Apple's 2018 Dark Mode session transcript, Apple's Mac User Guide, press and one third-party developer article).
  - macOS: the mean colour of the desktop under the window, blended with a grey, one colour per window, updated as it moves; window, under-page and content backgrounds; presented as dark only.
  - Not established: the blend's weight, colour space, update rate, displays, light on current versions.
  - Built, canvas only (no library component changed), branch kit/t612-wallpaper-tint at fddd2c383 [skip ci]:
  - 'Wallpaper tint: choose': Files and Messages over six wallpapers, switches for source (none, whole picture, under the window), strength (10/20/30% of the sample's chroma, lightness kept), chrome or chrome and content, material or opaque.
  - 'Wallpaper tint: the tones': each wallpaper's tones light and dark with text contrast.
  - Note: kit/docs/proposals/wallpaper-tint.md, with the contrast numbers (no candidate breaks contrast) and the compositor and framework asks.
  - Looked at off-screen at scale 2, light and dark; first pass done (strong lowered, wash lowered to 3%, headings, smoother thumbnails). Waiting for the coordinator to open the round.
- 2026-12-23T04:14Z checked: A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- 2026-12-23T04:15Z preview: canvas kit/t612-wallpaper-tint: Wallpaper tint: choose; Wallpaper tint: the tones
- 2026-12-23T04:15Z checked: A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- 2026-12-23T04:15Z The coordinator, 2026-12-23: looked at the agent's pictures (dark over the warm wallpaper with no tint and with a medium tint from under the window; light over the bright wallpaper at the strongest). The tint is plain to see against no tint, the text stays readable, and two windows over different parts of the wallpaper take different tones, as that candidate means to.
  - The agent's own pick: the whole picture's color, medium, chrome only (one color per output, nothing per frame, no window position given to apps).
  - The design round is open for the owner: the preview names the branch and the two entries.
- 2026-12-23T04:18Z Iteration 1 posted in the thread (the coordinator opened the round: preview on kit/t612-wallpaper-tint, both entries). Waiting for the owner.
- 2026-12-23T04:54Z No message from the owner in about 33 minutes after iteration 1. I stopped waiting; the coordinator resumes me when the owner writes.

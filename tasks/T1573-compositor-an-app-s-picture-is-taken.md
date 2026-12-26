---
id: T1573
title: Compositor: an app's picture is taken into a frame once it is finished
status: in-progress
owner: t1573-ready-pictures
area: kit
created: 2026-12-26
updated: 2026-12-26T00:58Z
parent: T1566
---

## Goal

A steady 120 pictures a second means that no app can make the desktop late (T1566).

An app hands over a picture when it has told the graphics card what to draw, not when the card is done. The desktop then draws with that picture, or shows it as it is (T1567), and its own frame can end only after the app's work.

So a window's new picture should be taken up when it is finished, and the last one kept until then. The library we stand on has what is needed for this. No new protocol is offered to apps in this task.

It comes before an app's own picture is shown directly by default (T1567).

## Done when

- [ ] It is shown on a hosted runner what happens today to the pointer and to another app's animation while one app's picture is not finished: measured, not only read in the code
- [ ] A window's new picture is taken into a frame only once it is finished; until then its last one stays, and nothing else on the screen is late
- [ ] What belongs together stays together: a window and its synchronized parts, a size given and the picture that answers it, a popup, a drag's picture, the pointer's
- [ ] A picture that is finished when it comes costs no frame more than today, read by turns over ten rounds
- [ ] Checks, each seen red with its fault, and the whole desktop run green

## Log

- 2026-12-26T00:44Z started
- 2026-12-26T00:44Z Branch kit/t1573-ready-pictures from origin/kit/joint-v (24cf1d9b8). Reading the code and the library's pin; then a plan to the coordinator.
- 2026-12-26T00:46Z Plan sent to the coordinator (message 10511). First look at a runner's fences started: hosted job gh-51872900818 on the throwaway branch kit/t1573-trial.
- 2026-12-26T00:58Z -

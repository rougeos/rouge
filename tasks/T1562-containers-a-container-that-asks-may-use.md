---
id: T1562
title: Containers: a container that asks may use the graphics card
status: in-progress
owner: t-gpu-container
area: os
created: 2026-12-25
updated: 2026-12-25T22:34Z
blocked: Stage 2 built: waiting for the coordinator (lab image of the branch for lab/gpu-container.sh, then the full run)
parent: T215
---

## Goal

A container that asks for it may use the computer's graphics card, Nvidia included. Never by default.

Decided by the owner (D400, point C4): through the standard device description (CDI), made by the image at start, asked for per container.

Today no description exists in the image, so Podman refuses every request for the card, and an open graphics driver works only by naming its device by hand.

What it opens: programs in a dev environment that compute or draw on the card.

## Done when

- [ ] On a computer with an Nvidia card, a person's own rootless container that asks for the card uses it: seen on the test PC, for computing and for drawing
- [ ] The same request works with a card of an open driver, tested in every build in a virtual machine
- [ ] A container that does not ask reaches no graphics device, and an account that is not signed in at the screen gets no more than it has today
- [ ] The description follows the machine: right after a start, a driver's late arrival and an update, and absent where there is no card

## Log

- 2026-12-25T21:29Z started
- 2026-12-25T21:34Z Stage 1: reading Podman 6.2.1, its CDI library and Nvidia's toolkit sources; measuring the driver's compute and video files
- 2026-12-25T21:37Z Stage 1 design written and sent to the coordinator: a small program of ours writes the description from a udev rule, no hooks; the image lacks Nvidia's compute and video libraries, which must be added
- 2026-12-25T21:37Z blocked: Stage 1 done: waiting for the coordinator's answer on the design (name for any card, which Nvidia files)
- 2026-12-25T21:38Z unblocked
- 2026-12-25T21:38Z The coordinator accepts the design: a small program of ours writes the description when a card appears, with no toolkit and no hook in the image.
  - Names: nvidia.com/gpu, amd.com/gpu and intel.com/gpu as their makers' tools use, and system/gpu=all for whatever card there is.
  - The Nvidia image gets the driver's compute and video libraries, which it lacks today: about 110 MB more to download. A container cannot compute on the card without them.
- 2026-12-25T21:38Z started
- 2026-12-25T21:38Z Design accepted by the coordinator (system/gpu for any card; compute and video files). Stage 2 started
- 2026-12-25T21:51Z Five pieces built and tried locally (unit tests seen red, CT11 green and red in a VM, lab script rehearsed without a card). Pushed base/gpu-container with the image, lint and accounts words
- 2026-12-25T21:54Z First push refused by GitHub (lint step over the script length limit); fixed with a step of its own and pushed again, run 51853282473
- 2026-12-25T22:25Z First run of the branch: the images, the lint and the new checks pass on x86_64; the container tests are still running (51853282473).
  - Before the merge: one run by hand with everything on, which also makes the image for the test PC. T568, T592 and T1172 go into that run.
- 2026-12-25T22:33Z Run 51853282473 green (images, lint, accounts; CT11 passes). rouge-nvidia: +274 MB uncompressed, +59 MB compressed. Size line added to spec 28 in a local commit, not pushed. No full run started
- 2026-12-25T22:33Z blocked: Stage 2 built: waiting for the coordinator (lab image of the branch for lab/gpu-container.sh, then the full run)
- 2026-12-25T22:34Z The coordinator has read the whole change. The branch's first run is green (51853282473).
  - The image for Nvidia computers grows by 59 MB to download (1,358 to 1,417 MB), less than the 110 MB expected.
  - T568, T592 and T1172 are joined in, and one full run with an image for the test PC is started.

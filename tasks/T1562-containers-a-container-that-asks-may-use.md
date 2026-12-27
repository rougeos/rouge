---
id: T1562
title: Containers: a container that asks may use the graphics card
status: done
owner: t-gpu-container
area: os
created: 2026-12-25
updated: 2026-12-26T14:29Z
parent: T215
---

## Goal

A container that asks for it may use the computer's graphics card, Nvidia included. Never by default.

Decided by the owner (D400, point C4): through the standard device description (CDI), made by the image at start, asked for per container.

Today no description exists in the image, so Podman refuses every request for the card, and an open graphics driver works only by naming its device by hand.

What it opens: programs in a dev environment that compute or draw on the card.

## Done when

- [x] On a computer with an Nvidia card, a person's own rootless container that asks for the card uses it: seen on the test PC, for computing and for drawing
- [x] The same request works with a card of an open driver, tested in every build in a virtual machine
- [x] A container that does not ask reaches no graphics device, and an account that is not signed in at the screen gets no more than it has today
- [x] The description follows the machine: right after a start, a driver's late arrival and an update, and absent where there is no card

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
- 2026-12-25T23:49Z Tried on the test PC with a real Nvidia card, in a person's own containers from Debian, Fedora and Python images: all sixteen checks pass.
  - A container that does not ask has no card.
  - One that asks computes on it with the right result, draws a triangle that is read back, has Vulkan, and encodes and decodes video.
  - One slip of the trial's own was repaired: it encoded a colour format the cards do not decode.
  - The full run is green (51858322420: 259 pass, 6 recorded).
  - It does not land yet. Its program runs as root, so it waits for both outside readings; the first is running, the second from 26 December (T1487).
- 2026-12-25T23:49Z checked: On a computer with an Nvidia card, a person's own rootless container that asks for the card uses it: seen on the test PC, for computing and for drawing
- 2026-12-25T23:49Z checked: The same request works with a card of an open driver, tested in every build in a virtual machine
- 2026-12-25T23:49Z checked: A container that does not ask reaches no graphics device, and an account that is not signed in at the screen gets no more than it has today
- 2026-12-25T23:49Z checked: The description follows the machine: right after a start, a driver's late arrival and an update, and absent where there is no card
- 2026-12-25T23:49Z blocked: Finished and tried on a real card. It lands after the second outside reading, which waits for the owner's answer in T1487 or for 26 December.
- 2026-12-25T23:57Z started
- 2026-12-25T23:57Z Repairs from the first outside reading started: the run becomes a small unit of its own; its own files are kept apart from what people read
- 2026-12-26T00:12Z Repair round: committed on the branch, not pushed. Unit tests red on the old program, green on the new, and the unit tried in a VM. The element was not rebuilt: the shared BuildStream cache says it is too full
- 2026-12-26T00:26Z The first outside reading is done, and its findings are repaired (base/gpu-container, dd078cfc3).
  - The program is shorter and runs in a hardened unit of its own, which udev starts over at each event.
  - A card that leaves Nvidia's driver is noticed, and an odd answer of the system describes no card that is not there.
  - The node of Nvidia's driver that sets the screen goes too: on the test PC every check passes without it.
  - Next: a run with the accounts and containers tests, then the second outside reading.
- 2026-12-26T00:28Z Modeset node taken out; gpu-cdi.bst builds. Pushed; accounts run 51870862316. A first push of the earlier commit slipped out (a chained command) and its run was cancelled by the second
- 2026-12-26T01:08Z Run 51870862316 (accounts) green at c2d5e6210; CT11 passes, the unit ran at a real start. Ready for both outside readers
- 2026-12-26T01:18Z The repaired form's run is green (51870862316): the unit ran at a real start of the virtual machine, and the containers test passes. The second form is with the first outside reader.
- 2026-12-26T01:26Z The first outside reader has read the second form: nothing that a person or a container could use, and no fault that keeps a computer from starting.
  - Two small points repaired: no name is written for the AMD computing node when no AMD card is left (with a test), and a list is written in a safer way.
  - Not taken: waiting for this before the sign-in, since nothing starts a container that early.
  - What is left: the second outside reader, then the last full run.
- 2026-12-26T12:02Z Both second readings taken: committed on the branch, not pushed. Unit tests red on the old program, green on the new; the unit's retries, stop and restart tried in a VM
- 2026-12-26T12:20Z Main merged (2b39e6f08), local checks pass, pushed with a full run: 51946780052
- 2026-12-26T13:49Z Full run 51946780052 on the branch's head is green, the test of a service begun again included. It lands after the joint branch.
- 2026-12-26T14:18Z Full run 51946780052 green, CT11 ten of ten. A real start of its aarch64 image: the unit is wanted by multi-user.target through its link and ran once, before the target was reached
- 2026-12-26T14:20Z The coordinator has read the final form whole. It lands on main now, together with the desktop's twenty-sixth build, so that main builds once.
- 2026-12-26T14:20Z done
- 2026-12-26T14:29Z While joining: the workflow's longest step had grown to the length GitHub allows. The initramfs check has a step of its own now.

## Result

On main. A container that asks for the graphics card gets it, one that does not has none (podman run --device system/gpu=all; spec 37 says the names).
Tried on the test PC with a real Nvidia card: computing, drawing and video. Tested in every build with a virtual card (CT11). Both outside readers have read it.

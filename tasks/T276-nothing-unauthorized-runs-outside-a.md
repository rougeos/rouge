---
id: T276
title: Nothing runs outside the sandbox but the system's own programs (D413): measure, then propose how
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-24T02:59Z
---

## Goal

Make sure no unauthorized program can run outside a sandbox (the owner, 2026-12-21, with D183: 'We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?').

D183 makes every unsandboxed program of a person equal to the person, so what may run unsandboxed is now where the security of services rests.

First a measurement, then a proposal for the owner (Q170).

## Done when

- [ ] Measured on our image, as a signed-in person:
  - every place a file can be written and then executed (the person's folder, /tmp, /run, /dev/shm, the runtime folder),
  - and every way to run code without executing a new file (the image's shells and interpreters on a script, a library preloaded, and the four planted configurations T255 found: a D-Bus activation file, a PipeWire configuration, a unit drop-in, a per-user Flatpak override)
- [ ] Read and tried: what the kernel offers to allow execution only from the verified image (an execution policy bound to fs-verity or dm-verity, mounts without the right to execute), whether our kernel is built for it, and what each breaks (developers, containers, Flatpak, the dev image)
- [ ] A proposal with options put to the owner: what 'authorized' means (in the signed image; signed by us; signed by anyone we list), how a developer still builds and runs code (in a container), and what is closed first

## Log

- 2026-12-24T02:29Z The owner made this a rule on 2026-12-23 (D413): no program runs outside the sandbox except the system's own.
  - In the owner's words, answering T346: "We won't allow any executable to run that isn't sandboxed, so this doesn't apply." And later: "Like if a user downloads an appimage or a binary, they can't run it pretty much."
  - So what "authorized" means is settled. What is open is how it is enforced.
  - A first look at main's image on the x86_64 test machine: a program copied to a place where a person can write starts, in all five places tried. The kernel's execution policy (IPE) is not built in; fs-verity is.
- 2026-12-24T02:29Z reworded the title; it was: Nothing unauthorized runs outside a sandbox: measure, then propose
- 2026-12-24T02:30Z started
- 2026-12-24T02:30Z Measurement started: reading the image's config and booting a VM of a recent green base run.
- 2026-12-24T02:31Z VM disk being built from main run 51476171720 (aarch64 TEST image, Secure Boot off in this VM). Plan: places and ways in; noexec trial; BPF LSM trial for telling the system's files and sandboxes apart.
- 2026-12-24T02:38Z Read: the upstream execution policy (IPE) judges a file by dm-verity volume or fs-verity file, and for our composefs root that means the data file under the overlay; it has no notion of who is running or of a sandbox. It is not built into our kernel.
- 2026-12-24T02:54Z Tried in the VM: a copied program starts in every folder the person can write; noexec there also stops the dynamic loader and preload, but breaks Flatpak and a container's mounted project folder, and is passed by the person's own tmpfs or overlay in a user namespace, or a memfd. A trial BPF LSM gate (file must be on the root's filesystem) passes none of those, breaks Flatpak and Podman, and can let one root-made cgroup through.
- 2026-12-24T02:56Z Measurement done in the VM (aarch64 TEST image) and the page for the owner drafted in build/t276/page.md: it recommends a small kernel rule of our own (BPF), with sandboxes marked by system services. VM stopped. Not done: IPE and IMA were not tried (IPE is not in the kernel); x86_64 and Secure Boot not checked. Waiting for the coordinator.
- 2026-12-24T02:59Z Further trial: a sandbox marked by process group admits a container started by root, but not Flatpak, which moves itself to a new scope and loses the mark. The mark has to follow the process. Page updated. VM stopped.

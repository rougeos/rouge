---
id: T210
title: The desktop on our OS: a quick loop for trying a build, then the desktop as an image element
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-29T23:20Z
---

## Goal

Brick 3 of the plan (specs/os-plan.md), with the desktop coordinator. Two things:

(a) a quick way to put a build of the desktop onto a running machine or VM of ours and start it as the session's compositor,

without building an image (a build takes 45 minutes; the image is read-only, so where such a build lives and how it is started is to be designed: the user's folder, or a system extension);

(b) the desktop as BuildStream elements in the image (kit's T074 holds the desktop's side: what it needs from the image, its first element).

The OS side of (b): the libraries the list finds missing, and building the renderer inside the build (one compile takes about 14 GB of memory, against 16 GB on a standard runner: to measure before it is promised).

## Done when

- [x] A documented command puts a desktop build on a running TEST machine and starts it as the session's compositor (brick 1)
- [ ] The gaps kit's T074 finds in the image are closed or are tasks
- [ ] The desktop's first element builds in CI on both architectures and its compositor starts in the user's session in a VM test

## Log

- 2026-12-18T23:28Z From the desktop coordinator's T074 (2026-12-18), and the OS coordinator's answers: (1) its agent has a draft element for the framework's native module and a one-job aarch64 workflow to measure the renderer's compile inside a BuildStream build;
  - allowed to push to base/kit-element and run it once, in its own workflow file, saving nothing to the cache, without the copy of freedesktop-sdk's cargo2 plugin it had fixed locally (LGPL; a copyleft file in the public MIT tree is the owner's call, D122).
  - (2) Instead of a source plugin: a step before bst runs 'cargo vendor --locked' and copies kit/ into a gitignored folder under os/, used as a plain local source; Cargo.lock keeps the crates pinned;
  - project.conf untouched.
  - (3) The project root stays under os/ for now.
  - (4) Noto Sans and Noto CJK to add to the image with this brick's first image change, after checking the CJK set's size; a cursor theme later.
  - (5) Node is not in freedesktop-sdk at our pin; whether the product carries it is the desktop coordinator's question to the owner
- 2026-12-19T00:24Z Measured by the desktop's T074 (run 50415043560 on base/kit-element, 2026-12-19): the framework's native module with the renderer built as a BuildStream element in 573 s with 4 jobs on a standard arm64 runner (4 processors, 15.6 GiB);
  - the runner's lowest available memory was 6.4 GiB, so about 9 GiB used at the peak, not the 14 GB seen on the laptop's build machine.
  - It fits a standard runner with room; the whole run took 14.5 minutes. The sandbox's own record of the peak was lost and is being fixed.
  - The element has since moved from the staging step to our cargo-vendor source (track 40 s, fetch 24 s, 473 crates, resolves offline); its second run, 50417611676, is in progress.
  - So the memory worry about building the desktop inside the image build is answered for the native module
- 2026-12-19T00:46Z The desktop's element on our cargo-vendor source in CI (run 50417611676, green): the plugin behaved (fetch 59 s on the runner, 473 crates, offline resolution with the fork's git crates);
  - memory as before, about 9 GiB at the peak. One spread to watch at the next performance review: the same compile took 14.5 min in this run against 9 min in the first, same flags;
  - the sandbox's own record of compiler settings and peak is still not captured (the desktop's fix rides with its next push). The desktop's write-up is on main: kit/docs/on-our-image.md
- 2026-12-19T03:22Z The desktop's own compositor (its first stage, on main at 9e975c82) ran on our image under our session through a drop-in, by the desktop coordinator's report.
  - Its proposal for an image element, answered by the coordinator:
  - element rouge/compositor.bst, built from our own repository pinned at a commit (a local source cannot reach outside the project's root, os/) with the crates through cargo-vendor, in the TEST/dev image only, with a lint check that no product image carries it;
  - done by the desktop's agent on base/compositor-element. Two stages: the element alone now;
  - after T237 is on main, a --compositor choice in the session tool (anvil stays the default and the reference of the contract's tests) and a new test that runs the same checks with the desktop's compositor in every build.
  - The default flips to the desktop's once its outside review is read and it has run on real hardware; that run on the lab desktop is the OS coordinator's to do, after T234
- 2026-12-19T04:13Z From the desktop's coordinator: its compositor's outside review is read and fixed on main (d29227e7; 38 findings, 37 real).
  - The element's first stage pins the tree before those fixes, so its binary goes into no lab image; the second stage moves the pin.
  - Two changes its tests will meet: layer-shell only with an option, and a popup grab refused without a real input serial
- 2026-12-19T06:03Z The desktop's compositor element, stage one: built on both architectures (2.5 minutes, largest compile 1.7 GB, its key stable under unrelated changes), by the desktop coordinator's report.
  - Asked: move its pin to the commit after the outside review's fixes before the merge, one more run, then the OS coordinator merges it;
  - so the lab image carries the reviewed binary and the run on real hardware does not wait for stage two. Stage two (the --compositor choice in the session tool) waits for T237;
  - ruling on its one known fault: the choice is per user, written by the session's leader in the user's own runtime unit folder, not in the folder every user's manager reads
- 2026-12-19T06:57Z Coordinator: read the four files of the compositor's element (the element with its two pins, the line in the TEST stack, own-elements, the lint check that no product image carries it) and the branch's run 50452208853, green on every job (arm64 image 22.4 minutes).
  - Merged to main with the pin after the outside review's fixes. Next: the compositor on the lab desktop's card, by hand through a drop-in, from the next lab image
- 2026-12-19T11:14Z Coordinator, on the lab machine (x86_64, Nvidia, 2560x1440) after the desktop's stage two and its pin landed on main (7c3bb2a1, ae7adcd7):
  - updated through bootc to main's lab image, 0 failed units, start-up 15.9 s. 'rouge-session start dev --compositor rouge' with nothing set up by hand:
  - the session's unit runs /usr/libexec/rouge-compositor as the user;
  - EGL 60.7 and Vulkan 61.0 fps; the background, the pointer and a client's window seen through the KVM;
  - kill -9 with a client connected: target down at 103 ms, a new process at 1054 ms, active at 1390 ms in the same session; stop leaves no socket, no drop-in, tty1.
  - Everything put on the machine removed. Main's run 50475130589 green in 42.8 min with G6, N1, PC, PA and PE (verdict lines read in the logs); image jobs with Node restored 19.4 and 25.3 min
- 2026-12-29T20:03Z started
- 2026-12-29T20:03Z Taking the open part of the first item: one command that puts a desktop compositor build on a running TEST machine (a Mac VM) and starts it as the session's compositor.
- 2026-12-29T20:18Z os/tools/desktop-loop is on branch base/desktop-loop: a compositor build (local, or a branch's CI build) goes onto a running TEST Mac VM and the session restarts with it; page: desktop/compositor/README.md, 'On a TEST machine'.
  - Tried on arm64 (2048 MB): a CI build up in about 50 s, undo 9 s; a program that cannot run is refused and the image's compositor put back.
- 2026-12-29T20:18Z Read by the coordinator: one command puts a compositor build on a running TEST machine in about 50 seconds, with a way back. It goes to main with the thirty-first image.
- 2026-12-29T20:20Z Second piece started: the same loop for the desktop's helper, then its other programs.
- 2026-12-29T20:24Z Helper loop: the plan is a bind mount of the branch's build over the image's file, from /run; the framework's workflow already keeps an arm64 helper. Trying it on a Mac VM.
- 2026-12-29T21:05Z The desktop loop now also takes the system helper, the menus reader and the two apps (bar/Dock and lock), alone or with the compositor of one commit (branch base/desktop-loop).
  - Tried on an arm64 Mac VM: a branch's compositor, helper and menus reader up in about 30 s; a helper or an app that cannot work is refused and the image's own comes back; undo and a restart bring back the image.
  - Fixed on the way: a use could leave the session stopped; now any failed step starts the image's own again, checked with a real shell.
  - For the desktop's coordinator: no workflow keeps the two apps' built files (about 1.4 MB); keeping them would let a branch's apps be tried too.
- 2026-12-29T21:05Z checked: A documented command puts a desktop build on a running TEST machine and starts it as the session's compositor (brick 1)
- 2026-12-29T21:05Z Coordinator: read and accepted at 9019901082. One command puts the compositor, the helper, the menus' reader, the bar, the Dock or the lock on a running TEST machine in about 30 seconds, and the image's own comes back when a build does not start. For image 31.
- 2026-12-29T21:14Z The desktop loop now builds the bar/Dock, the lock and other apps of the image itself, from a checkout (unpushed work too) or a branch's commit; an app builds in about 1 s.
  - Tried on an arm64 Mac VM: a visible change in the bar and in the lock up in 15 s; a failed build touched nothing; Task Manager ran the new build once opened.
  - No workflow needs to keep the apps' files for this.
- 2026-12-29T21:14Z Coordinator: read and accepted for image 31. The desktop loop can now build the menu bar, the lock and other apps of the image from a checkout, also from work that is not pushed.
  - A change was on screen 15 seconds after the command on an arm64 virtual machine; a build that fails leaves the machine as it was.
- 2026-12-29T23:02Z Adding the framework's native module to the desktop loop: self-test first, then a trial on a Mac VM.
- 2026-12-29T23:17Z Native module is in the desktop loop (branch base/desktop-loop). Mac VM trial with a kit run's module: desktop and Task Manager up with it; --undo gave back the image's (same hash).
- 2026-12-29T23:20Z The native module is in the loop too (f425fa1d28 on base/desktop-loop), read and accepted for image 31. Tried with a run of CI on an arm64 virtual machine: the desktop came up, Task Manager opened, and going back restored the image's file. The desktop's and the apps' coordinators have the command.

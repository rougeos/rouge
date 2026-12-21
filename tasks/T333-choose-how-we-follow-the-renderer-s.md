---
id: T333
title: Choose: how we follow the renderer's upstream after its rewrite
status: done
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T11:41Z
---

## Goal

The owner, 2026-12-21, on the renderer we build on:

"Let's also be critical of what they've changed. If it goes in directions that conflict with the project, we might decide to fork at some point."

And: "You can bring the results in a blocked task so that it's in my inbox."

This task carries the first such reading (the week from our fork's base, 2026-12-14, to upstream's head on 2026-12-21) and the owner's choice of how we follow upstream from here. The full text is kit/docs/renderer-upstream/2026-12-21.md, on the rebase's branch until it lands (task T042).

## Choice

How do we follow the renderer's upstream from here?

In one week upstream replaced nearly all of its outside foundations (windowing, GPU, text and fonts, layout, accessibility, D-Bus, image and SVG decoders) with its own new code, written by coding agents at hundreds of commits a day.

What we build on still exists, so following is possible. But the code that reads untrusted input is now days old and unfuzzed, upstream does not test our platforms, and moving to its head is a port of our patches, not a rebase.

The agent's verdict is to follow with care. Mine is the same with a gate: nothing of the new code reaches main or an image until our own suites have passed on it and I have measured it.

1. Follow, behind a gate (recommended): port our patches to upstream's head on a branch now. Main's pin, and so the image, moves only when our full suites are green on it on both architectures and its size, memory and pictures are measured; features we do not use are turned off. After that the pin moves every two to four weeks, not weekly, with security fixes picked in between, and a reading like this one each time.
2. Hold at our base for two to four weeks: let the rewrite settle before porting. Meanwhile pick only security fixes that touch code we run (one today: a use-after-free in Wayland drags). Cheapest now; our new renderer patches keep landing on the old base, and we learn nothing about whether head works for us.
3. Hard fork at our base now: keep the mature foundations (their own maintainers' fixes keep coming) and stop following. We take on the renderer's own code alone, about 825,000 lines, and port by hand whatever upstream fix we want.
4. Follow as the agent proposes, without the gate: port and move the pin as soon as the port's run is green.

Lean: 1

## Answer

- 2026-12-21T10:54Z option 1: Follow, behind a gate (recommended): port our patches to upstream's head on a branch now. Main's pin, and so the image, moves only when our full suites are green on it on both architectures and its size, memory and pictures are measured; features we do not use are turned off. After that the pin moves every two to four weeks, not weekly, with security fixes picked in between, and a reading like this one each time.; Let's give it a try.

## Done when

- [x] The reading written from the history, with commit ids, and its headline facts checked by the coordinator
- [ ] The owner's choice recorded as a decision
- [ ] The rebase (T042) carried out as the choice says

## Log

- 2026-12-21T10:45Z The reading, in short (the rebase agent's, 528 lines; the coordinator checked the headline facts against the history: 2,563 commits, 2,527 of them from one account; the vendored crates folder emptied; none of winit, wgpu, taffy, AccessKit, parley, skrifa or zbus left in the lock file; licence file unchanged; no fuzzing set-up).
  - In one week upstream replaced nearly every outside foundation with code of its own: windowing, the GPU layer and its shader compiler, text shaping and the font reader, layout, accessibility, D-Bus, SVG, every image decoder. First-party code went from 3.1 to 4.75 million lines, at 156 to 815 commits a day. It is written by coding agents at a rate nobody reviews line by line.
  - What we build on held: all 99 names our backend uses still exist. Our patches do not: 152 of the 202 files they touch moved, and three patches need rewriting. The next move is a port, not a rebase.
  - Against an operating system's needs: the code that reads untrusted input (fonts, images, SVG, D-Bus messages) is days old, with no fuzzing and about 2.5 times the unsafe code; memory-safety fixes are already landing in it. Upstream tests neither arm64 Linux nor a Wayland session, and removed the OpenGL fallback on Linux.
  - For us: fixes we want (layer shell, a use-after-free in Wayland drags that we run today, frame pacing, accessibility, the software painter); fewer crates to vendor; the spell checker's MPL crate replaced by one declared MIT (whether it is a port of the MPL code is not established).
  - A hard fork at our base keeps the mature foundations, and takes on 300 to 600 fixes a week to port by hand, about 825,000 lines to maintain alone.
  - Not established: whether head builds for us at all, binary size, build memory.
- 2026-12-21T10:45Z asked: How do we follow the renderer's upstream from here? In one week upstream replaced nearly all of its outside foundations (windowing, GPU, text and fonts, layout, accessibility, D-Bus, image and SVG decoders) with its own new code, written by coding agents at hundreds of commits a day. What we build on still exists, so following is possible. But the code that reads untrusted input is now days old and unfuzzed, upstream does not test our platforms, and moving to its head is a port of our patches, not a rebase. The agent's verdict is to follow with care. Mine is the same with a gate: nothing of the new code reaches main or an image until our own suites have passed on it and I have measured it. (1: Follow, behind a gate (recommended): port our patches to upstream's head on a branch now. Main's pin, and so the image, moves only when our full suites are green on it on both architectures and its size, memory and pictures are measured; features we do not use are turned off. After that the pin moves every two to four weeks, not weekly, with security fixes picked in between, and a reading like this one each time.; 2: Hold at our base for two to four weeks: let the rewrite settle before porting. Meanwhile pick only security fixes that touch code we run (one today: a use-after-free in Wayland drags). Cheapest now; our new renderer patches keep landing on the old base, and we learn nothing about whether head works for us.; 3: Hard fork at our base now: keep the mature foundations (their own maintainers' fixes keep coming) and stop following. We take on the renderer's own code alone, about 825,000 lines, and port by hand whatever upstream fix we want.; 4: Follow as the agent proposes, without the gate: port and move the pin as soon as the port's run is green.)
- 2026-12-21T10:45Z checked: The reading written from the history, with commit ids, and its headline facts checked by the coordinator
- 2026-12-21T10:54Z answered: option 1 (Follow, behind a gate (recommended): port our patches to upstream's head on a branch now. Main's pin, and so the image, moves only when our full suites are green on it on both architectures and its size, memory and pictures are measured; features we do not use are turned off. After that the pin moves every two to four weeks, not weekly, with security fixes picked in between, and a reading like this one each time.); Let's give it a try.
- 2026-12-21T11:41Z Answered by the owner: option 1, follow behind a gate, 'Let's give it a try.' Recorded as D215 (refines D67); the weekly rebase in AGENTS.md, spec 13, the fork's README and the plan is replaced by a move every two to four weeks behind the gate.
- 2026-12-21T11:41Z done

## Result

The owner chose to follow upstream behind a gate (D215). The port continues under T042; main's pin moves only when the gate is passed.

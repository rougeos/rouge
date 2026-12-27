---
id: T2054
title: Web view: the engine runs in a program of its own
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T12:51Z
---

## Goal

The engine that draws web pages leaves the app's process, with ready-made builds. It is step 2 of the engine's page (kit/docs/proposals/web-view-engine.md, section 7).

The owner's answer of 2026-12-27 on T1656 settles what it waited for (D255): each app with a page open runs an engine of its own, and it ends soon after the last page closes.

Two things to carry from the start, since our browser is built on the same web view:

- A page's request for the camera, the microphone, the location, notifications or the screen is a message with the site's name and an answer that may come later. In an ordinary app it is refused at first.
- The page's pictures stay the graphics card's own, without a copy (T1660).

Nothing of Chromium is compiled here. If pictures or keys arrive clearly later than in one process, the plan is looked at again before going on.

## Done when

- [ ] The engine runs in a program of its own inside the app's sandbox, on Linux and on macOS, and the app talks to it by messages of ours that name no engine
- [ ] A crash of the engine leaves the app's window and its other pages' state; the page says so and can be loaded again
- [ ] Measured against today's single process: the time from a key and a pointer move to the picture, memory for each app with a page open, and how soon it is given back after the last page closes
- [ ] It is stated who owns a picture at each moment, and a check covers a picture that is given back late or never
- [ ] What a hostile page or a hostile app could do with the messages is written down, and both outside readers have read the program before it merges

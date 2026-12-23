---
id: T742
title: One key into the agent mode, the skydive mode, and maybe a new terminal
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T11:01Z
---

## Goal

For later. The owner, 2026-12-23, answering the review of Omarchy (T607): "We will have quick modes to go into agent mode and even skydive mode (already mentioned in a file somewhere, find it). Let's also plan for maybe a quick new terminal and let's add more details about how Omarchy does it."

The skydive mode is D89, with its open design in Q204 and its task T116.

Three things reached by one key from anywhere:

- a quick way into the agent mode;
- a quick way into the skydive mode (T116);
- maybe a new terminal (T507), which opens in a development environment and never on the host (pillar 6).

How Omarchy does it, by its public manual (the full note is in T607's log):

- one key drops a console of half the screen's height over the dimmed desktop; it starts the person's agent the first time, and the same key hides it with the session kept;
- another opens a new terminal, in the folder of the focused terminal if there is one;
- a third returns to a lasting session.

To put to the owner when it starts: which keys, whether the terminal drops from the top or opens as a window, which environment a new terminal opens in, and what stays when it is hidden.

## Done when

- [ ] A design with the choices above put to the owner, with the agent mode's (T116) and the Terminal's (T507) sides agreed
- [ ] Built and checked: from any app, a full screen one included, the key works, and the same key goes back

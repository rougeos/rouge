---
id: D240
title: What every app may do on the desktop without asking
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D241, D255, D469]
refines: [D184]
specs:
  - specs/13-app-framework.md
---

# D240: What every app may do on the desktop without asking

Every app, sandboxed or not, may blur what is behind its own window, know when its picture reached the screen, know the screen's size and scale, know that fingers rest on the touchpad over its window, choose its own window's cursor, frame and corners, and ask to come forward after a press by the person. No app may read text that is only selected in another app.

**Status:** decided on 2026-12-23 by the owner, on tasks T609 and T511. One point is still open: reading what was copied (T781).

## Context

Permissions start from "block everything" (D184), and each one is ruled on by itself. The compositor is what an app talks to for its windows, and much of what it offers comes with the protocol: an app gets it by connecting. Writing down everything offered showed several things that every app already had and that nobody had decided.

## The rulings

| What | Every app? | The owner's words |
| --- | --- | --- |
| Blur what is behind its own window | Yes | "Yes, every app may use it; the timing limit is accepted; I want every app to be able to support blurring." |
| Ask to come forward, after the person's press | Yes | "Yes, every app may ask, under that rule; I think we can count opening in a terminal (and more generally: launched by another app) as a signal that triggers the 10s." |
| Read text that is only selected in another app | **No** | "No." |
| Know that fingers rest on the touchpad while the pointer is over its window | Yes | "Sure." |
| Know when its picture reached the screen | Yes | "Sure." |
| Know the screen's size, resolution and scale (not its maker or model) | Yes | "Sure." |
| Choose its own window's cursor, frame and corners | Yes, as little as possible for the cursor | "Maybe, it can be useful for specialty apps like CAD I suppose. But as much as possible let's try to make sure it happens as little as possible (partly through our cursor detection logic)." |

## Why

- **The blur:** the compositor draws it, and the app never gets the pixels. What is left is that an app can tell, from how long a frame takes, that something behind it changed. The owner accepted that.
- **Selected text:** an old habit of Linux desktops pastes with a middle click whatever is selected, so any app can read a selection that was never copied. Nobody coming from a Mac expects it.
- **Fingers at rest:** it is what lets a finger stop a glide.
- **The picture's time:** video players keep sound and picture together with it.
- **Cursors:** the desktop draws its own cursors. An app's own picture is shown only when it is none of the standard ones, which the desktop recognizes and replaces (D83, D218).

## What it costs

- Middle click no longer pastes a selection between apps. An app's own middle click inside its window is its own affair.
- Two apps that work together can still tell some things about each other's drawing from timing. That is accepted, not solved.

## Open

- Reading what was last copied. The owner asked whether the desktop could hold it back until the person pastes ("Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated?"). That is task T781.
- Whether apps that are not ours may keep the screen on: answered on 2026-12-23, D241.

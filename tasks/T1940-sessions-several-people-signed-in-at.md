---
id: T1940
title: Sessions: several people signed in at once, one in front
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T03:37Z
parent: T1939
---

## Goal

A second person signs in to a desktop of their own while the first one's stays open and locked behind it (D252, the owner's answer to T1276). This is the base system's part. The page that comes first is Kit's T1939.

What is there already: several people's folders can be open at once (test HC7), and a restart names the others who are signed in (D422).

What is missing:

- Each session gets a virtual terminal of its own. Today it is fixed at 8 (spec 34).
- The sign-in screen may come over a locked session of somebody else. Today it comes only over nothing, a session that is no person's, or the same person's own.
- A sign-in while another session runs, and the way back to a session that is open and locked, always with its person's password.
- What belongs to the session in front alone: the screen, the keyboard, the camera, the microphone, the sound. What the login service and the sound server do about it by themselves is read on an image first.
- When memory runs out, apps of the people behind are paused before those of the person in front (T1308).
- The sleep times, updates and the space on the disk with several people signed in.

## Done when

- [ ] The page (T1939) is agreed, with what belongs to the base system in spec 34 and spec 26
- [ ] Two people signed in on an image: each comes to the front with their own password only, and neither sees the other's screen
- [ ] The camera, the microphone and the sound follow the session in front, seen in a test
- [ ] The time from one person's locked screen to the other's desktop has a limit in the tests

## Log

- 2026-12-27T03:37Z The desktop's coordinator has our part and what we would like the page to settle first:
  - what a session behind may go on doing
  - one way only between two people, always with a password
  - what the desktop behind costs, and that a refusal comes before the password when memory is short

---
id: T2572
title: Apps: a press on Open in the first start's question brings the app to the front
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
---

## Goal

An app that is started without a press on the desktop, for example by a command in a terminal, opens behind the window in use and asks for attention. That is meant: nothing may take the keyboard from the person by itself.

At its first start, though, the person is asked what the app may do, and presses Open. That is a press for this app, so its window should come to the front.

Seen on the test computer on 2026-12-29 with ten apps that were started over the network: after Open, each came up behind Files. From the dock and the launcher they come to the front already.

## Done when

- [x] An app that was started without a press (from a terminal or by another program) comes to the front after the person presses Open in the question of its first start
- [x] An app whose question the person did not answer, or that starts without a question, still opens behind and asks for attention
- [x] Checked with the real service on both processors, and seen to fail without the change

## Log

- 2026-12-29T10:36Z assigned: t2572-open-front
- 2026-12-29T10:36Z started
- 2026-12-29T10:39Z Cause: a start with no token (command, another program) left the answered question with nothing to make good. The compositor now gives that press to the app (once, 10 s, last press only); committed and pushed. Checks next.
- 2026-12-29T10:40Z Checks started: compositor step on arm64 gh-52503100908 and x86_64 gh-52503121342; whole way with the real permissions service gh-52503111112 (arm64) and gh-52503131540 (x86_64).
- 2026-12-29T11:57Z Checks done on e77ac36d0b, arm64 and x86_64.
  - Compositor step: 944 pass, 0 fail (gh-52503100908, gh-52503121342); each of four faults seen red.
  - Real permissions service: 9 pass, 0 fail (gh-52512337517, gh-52512356858); without the change and each of three faults seen red. That job's copy of the service had another answers socket and accepted the container's control group.
  - Not run: the full desktop and kit workflows, and a real Flatpak start on the image.
- 2026-12-29T11:57Z checked: An app that was started without a press (from a terminal or by another program) comes to the front after the person presses Open in the question of its first start
- 2026-12-29T11:57Z checked: An app whose question the person did not answer, or that starts without a question, still opens behind and asks for attention
- 2026-12-29T11:57Z checked: Checked with the real service on both processors, and seen to fail without the change
- 2026-12-29T11:58Z Read by the coordinator and accepted for the 72nd build (kit/t2572-open-front, 9b668d8f12).
  - The cause: an app started from a terminal or by another program brings no proof of a press with it, so its window opened behind the others though the person had just pressed Open. The press on Open now goes to that app's first window: once, for ten seconds at most, and only while it is the last press.
  - Known and left: an app that is open already and gets a second start keeps its window behind. A real start from a terminal on the test PC is still to be seen.
- 2026-12-29T11:58Z assigned: kit-coordinator
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). A press on Open in the first start's question brings that app's first window to the front.

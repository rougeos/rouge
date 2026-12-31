---
id: T2804
title: Desktop: say on the screen that a file window could not open because Files is not responding
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T935
---

## Goal

When an app asks for a file and Files cannot show its window, the app is told that it failed, and most apps then say nothing. The owner decided on 2026-12-26 that the desktop says it itself.

The words are decided in desktop/portal/docs/file-dialogs.md: "Firefox asked for a file, but Files is not responding. Try again."

## Done when

- [ ] When Files cannot start, hangs or ends, the person sees one short notice that names the app that asked
- [ ] It comes once for a request, never for Cancel, and an app cannot use it to write words of its own on the screen
- [ ] A check with the real desktop fails without it

## Log

- 2026-12-30T19:12Z started
- 2026-12-30T19:17Z Built on kit/files-notice (cc0dc5d0c4): rouge-portal writes the failed case and app to a file in its runtime folder; the desktop's notices say it, one at a time, one a minute an app. Checks are about to run on hosted machines.
- 2026-12-30T20:22Z Checks passed on hosted arm64 and x86_64 at 001360716c (runs gh-52827050418, gh-52827065426): the new check passes with the change and fails without it; pictures looked at in light and dark. Left: the coordinator's full workflow run.
- 2026-12-30T20:25Z assigned: kit-coordinator
- 2026-12-30T20:25Z Read and accepted, with its pictures; joined into the 82nd build's branch (68e616cf9f). Left: seen on an image with the real Files.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".

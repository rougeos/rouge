---
id: T1067
title: Compositor: a size an app gives itself lasts, also when it sizes in steps
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

A person resizes a window, and its app takes a size near the one it was given: a terminal fits its cells. Later the app gives itself another size. When the keyboard next comes back to it, the compositor asks for the old size again, and undoes the app's choice.

T983 closed this for an app that takes exactly the size it is given. T1059 found that one that sizes in steps is left out.

The rule becomes: the size counted as taken is the one the client commits once every configure is acknowledged, whatever it is.

## Done when

- [x] A window whose client answers a given size with one near it (a terminal's cells) and later takes a size of its own keeps that when the keyboard comes back; the check has such a client, and fails without the change
- [x] The other lines of T983, and the steps on sizes, pass in both renderers
- [x] The comment on the material's own shadow, and what the renderer's notes say of T980, are true again

## Log

- 2026-12-23T21:46Z 40aa811a4 on kit/t983-stepped-size: the size a client commits once every configure is acknowledged is its answer, whatever it is; the check has a client that answers 352x232 to 360x240. One hosted job runs (gh-51445587531, arm64), with the old rule as its contrast.
- 2026-12-23T21:57Z Hosted job gh-51445587531 passed (arm64): 289 unit tests, clippy, six steps in both renderers. With the old rule exactly the new client's line fails, once in each renderer. The head is with the coordinator; x86_64, a real terminal and the whole check are not run.
- 2026-12-23T21:57Z checked: A window whose client answers a given size with one near it (a terminal's cells) and later takes a size of its own keeps that when the keyboard comes back; the check has such a client, and fails without the change
- 2026-12-23T21:57Z checked: The other lines of T983, and the steps on sizes, pass in both renderers
- 2026-12-23T21:57Z checked: The comment on the material's own shadow, and what the renderer's notes say of T980, are true again
- 2026-12-23T21:58Z Read by the coordinator and in the fifth tree. An app that commits once more at its old size before it draws its answer keeps the size it has: accepted.
- 2026-12-23T22:44Z done

## Result

On main in 16b825f78; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

---
id: T357
title: Compositor: a popup grab right after a press on a new window is sometimes dismissed at once on GLES
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-21
updated: 2026-12-21T15:59Z
---

## Goal

A check of our compositor fails about one run in thirty on the GPU renderer, and the cause may be in the compositor.

The stuck step's S1 on GLES, 'a client holding a popup grab that stops answering: its popup dismissed', failed three times in the desktop workflow's 88 runs since 2026-12-19 (50765731606's first attempt, 50773801342, 50800272469), with 'ok done 1': the popup is dismissed within 300 ms of opening, before the client is made unresponsive.

The check does a roundtrip before taking the click's serial, so it is not a count read too early (T355 fixed those). The compositor agent's guess, not verified: the compositor refuses the grab after a click on a window that has only just opened, under GLES.

## Done when

- [ ] The cause, with evidence: the compositor's log and the protocol's messages around a failing start, reproduced or read from the three failed runs
- [ ] If the compositor refuses a grab it should grant (a press on a window just opened): the fix, with a check that fails without it on both renderers
- [ ] If it is the check: the check fixed the way T355's were

---
id: T2364
title: Files — Find a shared folder on the network and keep working when the connection drops
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T10:23Z
blocked: Waiting for the T104 service proposal and Kit’s file handoff to check access and recovery together. OS is collecting the owner choices.
parent: T104
---

## Goal

A person should be able to open a film straight from a shared folder in an editor and understand what is safe if the server disappears.

The lead coordinator requested the Files part of the SMB design on 2026-12-28. OS leads T104 and the questions for the owner under Q164.

Compare the sidebar and busy state with external disks in T2032. Cover nearby servers, a typed address, separate accounts, reconnecting and progress when a save is uncertain.

This is the design proposal. The preview and implementation follow agreement on the cross-area design.

## Done when

- [x] Describe finding a server, signing in, saving or forgetting a share and disconnecting it in Files. Cover a share in use by another app.
- [ ] Agree with OS and Kit on the information Files and the chooser need for a sandboxed video editor, a broken connection and a safe recovery. Pass open choices to OS for the single T104 proposal.

## Log

- 2026-12-28T10:22Z started
- 2026-12-28T10:22Z Sent the first proposal to OS and Kit for T104. Opening a server and typing an address should lead to the same sign-in, even if the server will not list its shares.
  - Keep the saved location separate from the saved login. Show who is still using a share and which saves the server confirmed. A reconnection alone cannot prove a write succeeded.
- 2026-12-28T10:23Z checked: Describe finding a server, signing in, saving or forgetting a share and disconnecting it in Files. Cover a share in use by another app.
- 2026-12-28T10:23Z The Files proposal in spec 16 includes a direct address for an unlisted share, one saved list per person, a project-folder handoff and a trial with duplicate server names and interrupted saves. OS will circulate the proposed calls before agreement.
- 2026-12-28T10:23Z blocked: Waiting for the T104 service proposal and Kit’s file handoff to check access and recovery together. OS is collecting the owner choices.

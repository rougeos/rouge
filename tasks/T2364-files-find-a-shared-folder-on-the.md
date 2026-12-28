---
id: T2364
title: Files — Find a shared folder on the network and keep working when the connection drops
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T12:32Z
blocked: Waiting for Kit to confirm how a single video and a project folder reach the editor and how to isolate reads that may stall. OS has the Files proposal for Q164.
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
- 2026-12-28T10:48Z OS and Kit both confirmed the single T104 proposal. OS has the Files interaction and Kit’s suggestions. The design will cover the real path needed by a sandboxed editor before implementation is planned.
- 2026-12-28T10:54Z unblocked: The T104 draft is available. Comparing discovery, sign-in and file handoff against the proposed Files flow.
- 2026-12-28T10:55Z Read the T104 draft. Discovery can run only while Network is open. The sidebar can use the system list without touching a stalled path. Use a change in link state to invalidate old listings even when open documents keep the same connection.
  - Asked OS for selectable targets when names are shortened, a single sign-in through share selection and the exact subfolder in a typed address. Pending writes must stay visible during sign-in. The busy dialog needs a way to find the apps and a loss notice needs a share name even after disconnection.
- 2026-12-28T10:55Z blocked: Waiting for OS and Kit to clarify the share picker, unsaved data during sign-in and the busy dialog in the T104 draft.
- 2026-12-28T10:57Z unblocked: OS has addressed the four Files issues. Checking the revised wording.
- 2026-12-28T10:57Z Read the revised draft. The service distinguishes duplicate labels and can complete one choice without a second password prompt. The requested folder is separate from the share root. Pending writes remain visible through sign-in and the service rejects a reply about an old connection.
  - The desktop can identify busy apps without reading the stalled share. A notice has both names even after the share leaves the list. Sent agreement to OS and asked Kit to confirm file and folder handoff and responsiveness.
- 2026-12-28T10:57Z blocked: Waiting for Kit to confirm how a single video and a project folder reach the editor and how to isolate reads that may stall. OS has the Files proposal for Q164.
- 2026-12-28T12:32Z OS measured that four stalled file calls can delay listing Home by more than 15 seconds. A worker thread shares that limit. Draw a share from its state alone and keep operations that can stall out of the local file process.
  - The chosen folder reached the editor in the sandbox. Waiting for Kit and the single-file result.

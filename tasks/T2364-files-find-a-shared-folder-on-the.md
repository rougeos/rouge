---
id: T2364
title: Files — Find a shared folder on the network and keep working when the connection drops
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T17:26Z
parent: T104
---

## Goal

A person should be able to open a film straight from a shared folder in an editor and understand what is safe if the server disappears.

The lead coordinator requested the Files part of the SMB design on 2026-12-28. OS leads T104 and the questions for the owner under Q164.

Compare the sidebar and busy state with external disks in T2032. Cover nearby servers, a typed address, separate accounts, reconnecting and progress when a save is uncertain.

This is the design proposal. The preview and implementation follow agreement on the cross-area design.

## Done when

- [x] Describe finding a server, signing in, saving or forgetting a share and disconnecting it in Files. Cover a share in use by another app.
- [x] Agree with OS and Kit on the information Files and the chooser need for a sandboxed video editor, a broken connection and a safe recovery. Pass open choices to OS for the single T104 proposal.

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
- 2026-12-28T12:53Z OS recorded Kit’s agreement in T104 that file operations on a network share need their own process. The editor received a chosen folder in a sandbox. The single-video result is still open.
  - OS also found that writes could stall indefinitely after an intermittent connection. Keep unconfirmed saves visible until the service can establish their outcome.
- 2026-12-28T12:53Z blocked: Waiting for OS to reproduce the stalled writes in T104 and settle recovery with Kit. Confirm the single-video handoff as well as the project folder before finalizing the Files proposal.
- 2026-12-28T14:56Z Read the updated T104 image trial. With four blocked file calls, Home took over 15 seconds in the same process and 1 ms with a separate process. Kit tracks isolation per connection in T2381.
  - The sandboxed editor received a chosen project folder or one film. It could save the film in place without seeing its neighbour. This trial used a direct handoff. It did not exercise the document portal or saving by replacement.
  - OS reproduced stuck writes after 10 of 13 interrupted connections and 3 of 3 server hangs. With the proposed smaller writes, none stuck in 29 and 30 trials respectively. A save still took up to 63 seconds to confirm. Reconnecting alone does not confirm a save.
- 2026-12-28T14:56Z blocked: Waiting for Kit and OS to confirm the single-file and project-folder choices in T104 and who will check that a stalled share cannot hold up local documents through the portal.
- 2026-12-28T14:56Z unblocked: OS confirmed the separate file and folder choices and took the document portal check in T104. Aligning the Files proposal with the staged rollout.
- 2026-12-28T14:57Z Agreed with OS and Kit on the Files part of the T104 proposal. Choosing one film gives just that file. Editors that replace a file by renaming another need a separate folder request. The project folder at its real path is proposed for stage 3.
  - Stage 1 access through the document portal depends on two checks. Kit checks its file dialog portal in T2381. OS checks the shared document portal against an unreachable server in T104. If it stalls, use the later direct handoff. OS has the open choices for Q164.
- 2026-12-28T14:57Z checked: Agree with OS and Kit on the information Files and the chooser need for a sandboxed video editor, a broken connection and a safe recovery. Pass open choices to OS for the single T104 proposal.
- 2026-12-28T14:58Z done
- 2026-12-28T15:10Z Follow-up with Kit T2381 and OS T104. Files and the chooser need isolated calls per connection before browsing shares. Show slow reads after two seconds if the server still answers. Stop the read after 30 seconds. A save stays pending separately.
  - D505 rules out Rename or Move where another file could be overwritten. For an uncertain save, compare the exact revision with the server without repeating the write. Keep local work if the outcome is still unknown.
- 2026-12-28T15:41Z Read T2381’s two-share trial at 9eb400ed7 and answered Kit and OS. D505 requires one atomic rename that refuses a taken name. Creating a link first leaves intermediate names visible.
  - The trial left an older version under a temporary name in 904 of 1,000 attempts with continuous saves. Keep Rename and Move unavailable on shares without the guarantee. A separate Copy must leave the original intact.
- 2026-12-28T17:06Z T104 draft update for Files. If a previously encrypted connection can no longer be encrypted (not_encrypted), show that the folder stayed disconnected and explain why.
  - Keep this separate from a wrong password and from a server that cannot sign a connection (not_signed). The service interface is still a draft.
- 2026-12-28T17:26Z Agreed with Kit on the T2381 proposal for quitting while a server is unreachable. The app can close while its separate process finishes the save. The app keeps its local copy until the server confirms that revision at its final name. Reopening must not repeat the write.

## Result

The Files proposal is in spec 16 at a63d56868. OS and Kit agree on discovery, sign-in, recovery and separate requests for a film and a project folder. OS holds the owner choices in T104.
Implementation is still ahead. T2381 and T104 will check that local documents remain usable during a network outage before anyone promises the portal route.

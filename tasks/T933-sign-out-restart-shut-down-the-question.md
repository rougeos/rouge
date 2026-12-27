---
id: T933
title: Sign out, restart, shut down: the question when work is unfinished
status: queued
owner: t2200-system-menu
area: kit
created: 2026-12-23
updated: 2026-12-27T21:25Z
---

## Goal

Before a session ends, the person sees which apps have unfinished work and what it is, and can go back or end it all the same (T858's last step; the owner's answer is on T799).

The compositor and the framework already know: an app says it with setUnfinishedWork (T858), and the login service lists it.

The dialog is a design round with the owner first. It stands on a menu that opens out of the menu bar (T879) and on the call that ends a session (T878).

## Done when

- [ ] A design round: what the dialog says for one app, for several, and for an app that does not answer; the owner has said yes
- [ ] Sign Out, Restart and Shut Down show it only when something is unfinished, and end at once otherwise
- [ ] An app that has stopped answering cannot hold the session: the check has one
- [ ] The names shown are the installed apps' names, never a text an app wrote as its own name

## Log

- 2026-12-23T17:17Z blocked: T878 (the call that ends a session) and T879 (a menu out of the menu bar)
- 2026-12-24T01:32Z The call that ends a session (T878) has its form. It is on the branch base/leave and not on main yet.
  - Socket: /run/rouge-leave/socket, Varlink, one call a connection, asked with "more". The document is os/services/leave/README.md.
  - Calls: com.rougeos.Leave.SignOut(), .Restart(evenWithOthers), .ShutDown(evenWithOthers).
  - The first reply can be the last: do not wait for "begun".
  - "unknown" is not a refusal: nothing was begun, and the menu can offer to try again. "refused" is one.
  - When others are signed in, the answer names up to ten people and says how many more there are. The names and texts are other people's words: show them as plain text.
  - The person's own apps are not in any answer: the desktop asks about them before it calls.
  - After "begun" the desktop covers its windows. It takes the cover away by itself after 45 s for a sign-out, 35 s for a restart.
- 2026-12-26T09:05Z D422 (2026-12-26): with someone else signed in, a restart or a shutdown needs an administrator's password, and the question says only who is signed in, nothing of what they do. It comes in two stages.
  - First: Sign Out, Restart and Shut Down work when nobody else is signed in. With someone else, the answer has the names, and the dialog says that an administrator is needed.
  - Later: the desktop asks for the password itself, in the field of the lock's password (T1516). It needs T1307 and the sign-in screen's part of the base first.
  - The interface comes into this task from the OS coordinator before it is on main.
- 2026-12-26T09:16Z Not on main yet: the calls that sign out, restart and shut down, in the form they will have there (T878, stage 1). This replaces the entry of 2026-12-24.
  - Socket: /run/rouge-leave/socket, Varlink, one call a connection, asked with "more": true. The document is os/services/leave/README.md on the branch base/leave.
  - Calls: com.rougeos.Leave.SignOut(), .Restart() and .ShutDown(). None has a parameter: evenWithOthers is gone.
  - Begun is {"parameters":{"state":"begun"},"continues":true}. Cover the windows at this state and at nothing else; at a state you do not know, wait for the next reply.
  - With someone else signed in, Restart and ShutDown answer com.rougeos.Leave.AdministratorNeeded {people: ["marie"], more: 0} and do nothing (D422). The names are account names, ten at most, and "more" says how many there are beside them. What the others are doing is not said.
  - Held {lines: [{who, why}]} means that the system has to finish something first, for example a firmware update.
  - Failed {reason}: "unknown" means nothing was begun and the menu can offer to try again; "refused" means the system refused it; "notYet" means it may still happen. After "begun" also signOutFailed, stillSignedIn and takenBack.
  - An error you do not know means that it does not happen: say so.
  - The first reply can be the last. Names and texts are other people's words: show them as plain text.
  - After "begun" the desktop takes its cover away by itself after 45 s for a sign-out and 35 s for a restart.
  - Later (T878, stage 2): the question for an administrator's password. It adds a state before "begun" and an error for a question that was given up. What is written for stage 1 goes on working.
- 2026-12-27T21:24Z unblocked
- 2026-12-27T21:24Z Both things it waited for are on main: the call that ends a session (T878, stage 1) and a menu out of the menu bar (T879). It goes on together with the system menu, in one design round.
- 2026-12-27T21:25Z assigned: t2200-system-menu

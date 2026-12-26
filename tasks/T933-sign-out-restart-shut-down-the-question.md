---
id: T933
title: Sign out, restart, shut down: the question when work is unfinished
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-24T01:32Z
blocked: T878 (the call that ends a session) and T879 (a menu out of the menu bar)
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

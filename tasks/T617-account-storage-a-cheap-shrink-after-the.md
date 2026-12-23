---
id: T617
title: Account storage: a cheap shrink, after the sign-out has answered
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T05:05Z
---

## Goal

The owner chose (2026-12-23, answering T050, decision D404) to keep the resizing of a person's folder and make it cheap, and added: 'Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such).'

Today the account service shrinks the folder inside the sign-out, with a limit of 10 s: at 100 GiB a sign-out took 4 to 10 s and wrote 3 to 12 GiB, and one in three gave nothing back (spec 31, section 5b).

What to build, in the account service:
- the shrink reads where the folder's data ends and picks a size that will be accepted, where today it tries sizes that are refused after moving data;
- the full shrink only where it gives room to someone (another account, or an update waiting for room); otherwise only the empty end is cut, which moves nothing;
- the 5-second pass commits only after the service's own resizes;
- the giving back runs after the sign-out has answered: the person sees the sign-in screen as soon as their programs are ended and their data is flushed;
- a sign-in of the same person, of another person, a restart, a shutdown and an update that arrive during it are each handled, none waiting for the whole of it.

To settle in the design before any code, and to bring back to the coordinator: what state the folder is in between the answer and the end of the giving back (who can reach it, where its key is, for how long at most), since a folder that stays open after the screen says signed out is a change to what sign-out promises; and what a power cut in that time leaves.

## Done when

- [ ] A short design is read by the coordinator before code: the folder's state after the sign-out has answered, its bound in time, and each event that can arrive meanwhile
- [ ] The three changes are built, with the lab PC's numbers of spec 31 5b measured again on aged folders of 10 and 100 GiB
- [ ] Sign-out answers without waiting for the giving back, measured; a sign-in during it works and loses nothing, in the VM tests
- [ ] A restart, a shutdown, an update and a power cut during it are each tested
- [ ] Both outside harnesses have read the change to the account service before it merges

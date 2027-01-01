---
id: T3044
title: Terminal: with no environment left, say how to add one
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:05Z
blocked: Terminal cannot tell whether Developer Mode is on: its one call, List, answers the same either way, and it has no other source. Needs the system to say it (a field in List's reply), or other words. Nothing changed yet.
parent: T3041
---

## Goal

When an account has no development environment, Terminal says “No development environments found.” and sends the person to Settings, Account, to check that Developer Mode is on. Read in the code, 2027-01-01.

That is the wrong cause when Developer Mode is on and the last environment was removed. Terminal is then to say that an environment is needed, and to lead to Settings, Environments, where one can be added. With Developer Mode off, or for a person who may not turn it on, today’s words stay.

It joins with the words for downloads that wait for the owner (T2987).

## Done when

- [ ] With Developer Mode on and no environment, Terminal leads to the place where one is added
- [ ] With Developer Mode off, and without an administrator account, the words are those of today
- [ ] Seen on an installed image

## Log

- 2027-01-01T12:04Z blocked: Terminal cannot tell whether Developer Mode is on: its one call, List, answers the same either way, and it has no other source. Needs the system to say it (a field in List's reply), or other words. Nothing changed yet.
- 2027-01-01T12:04Z Terminal cannot know today whether Developer Mode is on: the system’s answer is the same either way. Asked of OS: T3047.
  - The words are ready: “No development environments found.” and “Add one in Settings → Environments.”
- 2027-01-01T12:05Z Coordinator chose a dev_mode field in List's reply, to be asked of OS. Terminal waits for it. Words agreed: 'No development environments found.' / 'Add one in Settings → Environments.', no button.
- 2027-01-01T12:05Z OS makes its part for image 41: the list says whether Developer Mode is on, and leaves it out where that is not known (T3047). Kit’s reader follows the same day, then Terminal can use it.

---
id: T863
title: First run before any account: the base's half
status: in-progress
owner: first-run agent
area: os
created: 2026-12-23
updated: 2026-12-23T14:47Z
---

## Goal

What the base gives the first run of a new computer, before anybody has an account.

The owner wants onboarding to cover the broader first run (T497, as the apps coordinator relays it). The steps before the first account cannot be an app of a person: there is no person yet, and no folder to save answers in.

What is decided already (spec 04): the first run names the computer and creates the first account, which is an administrator, with its password and a recovery key that is shown once. Networks, devices and the name are the computer's, not a person's.

What is missing, read on our image on 2026-12-23:
- Nothing on the image does any of this. Accounts are made by a command, as root.
- A language, keyboard or time zone that is set today is forgotten at the next start, because that part of the system is made again each time.
- No program without rights may create the first account.

## Done when

- [ ] A page agreed with the apps and desktop coordinators: the steps, which come before the account and which after, and who draws them
- [ ] Where the answers from before the account are kept: each one in the place it belongs to, so that a restart in the middle asks only what is missing
- [ ] The one narrow way in which the setup screen creates the first account, closed for good once one exists
- [ ] Language, keyboard and time zone that hold after a restart, for the computer and for each person

## Log

- 2026-12-23T14:24Z Coordinator: the apps and desktop coordinators have a proposal: the first account is the line. Before it: language, keyboard, network, time zone, the computer's name, the account itself, drawn by a program of the image. After it: everything that is the person's, in the Onboarding app. Decided of this is only the name and the first account (spec 04); the rest is proposed.
- 2026-12-23T14:26Z Coordinator: the owner is asked in T864 (area apps) where the line between setup and the signed-in desktop runs. The base's half follows that answer.
- 2026-12-23T14:44Z assigned: first-run agent
- 2026-12-23T14:44Z Coordinator: the design is started without waiting for T864: the page has to hold for both answers and say what differs.
- 2026-12-23T14:45Z started
- 2026-12-23T14:47Z Read: the state model, the account service and its code, the session and boot specs, the decisions on what the computer may keep.

---
id: T864
title: Onboarding — Where does first setup cross into the signed-in desktop?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:27Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T497
---

## Goal

Resolve Q502 for the OS onboarding flow. Separate setup for this machine from choices that belong to each account. Only the system can create the first account and handle its credentials.

A sample can show the full journey while Apps, Kit and OS agree on the handoff.

## Choice

Should first setup look like one continuous flow with a handoff at the first sign-in?

I recommend starting with Welcome and accessibility, language and keyboard, optional network, time zone and the computer name. The system creates the first administrator account and shows the recovery key once. The desktop then offers personal choices such as appearance, apps, accounts and backup. Later users start with their own choices.

An alternative is to keep only the essentials before sign-in and defer network and time zone to the desktop. Either way, setup works offline and the sample will never ask for a real password.

1. Use the full flow and hand off at sign-in.
2. Keep network and time zone for after sign-in.

Lean: 1

## Done when

- [ ] Record which screens run before and after sign-in, who owns them and where interrupted setup resumes.

## Log

- 2026-12-23T14:25Z started
- 2026-12-23T14:25Z asked: Should first setup look like one continuous flow with a handoff at the first sign-in? I recommend starting with Welcome and accessibility, language and keyboard, optional network, time zone and the computer name. The system creates the first administrator account and shows the recovery key once. The desktop then offers personal choices such as appearance, apps, accounts and backup. Later users start with their own choices. An alternative is to keep only the essentials before sign-in and defer network and time zone to the desktop. Either way, setup works offline and the sample will never ask for a real password. (1: Use the full flow and hand off at sign-in.; 2: Keep network and time zone for after sign-in.)
- 2026-12-23T14:27Z OS reviewed the proposed sequence in #6404. Show accessibility from Welcome, set the keyboard before typing, make offline an equal choice, and mark any sample recovery key as invented. No system writes in the trial.

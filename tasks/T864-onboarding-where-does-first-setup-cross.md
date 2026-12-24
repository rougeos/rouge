---
id: T864
title: Onboarding — Where does first setup cross into the signed-in desktop?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-24T00:49Z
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

## Answer

- 2026-12-24T00:45Z option 1: Use the full flow and hand off at sign-in.

## Done when

- [x] Record which screens run before and after sign-in, who owns them and where interrupted setup resumes.

## Log

- 2026-12-23T14:25Z started
- 2026-12-23T14:25Z asked: Should first setup look like one continuous flow with a handoff at the first sign-in? I recommend starting with Welcome and accessibility, language and keyboard, optional network, time zone and the computer name. The system creates the first administrator account and shows the recovery key once. The desktop then offers personal choices such as appearance, apps, accounts and backup. Later users start with their own choices. An alternative is to keep only the essentials before sign-in and defer network and time zone to the desktop. Either way, setup works offline and the sample will never ask for a real password. (1: Use the full flow and hand off at sign-in.; 2: Keep network and time zone for after sign-in.)
- 2026-12-23T14:27Z OS reviewed the proposed sequence in #6404. Show accessibility from Welcome, set the keyboard before typing, make offline an equal choice, and mark any sample recovery key as invented. No system writes in the trial.
- 2026-12-24T00:45Z answered: option 1 (Use the full flow and hand off at sign-in.)
- 2026-12-24T00:49Z D528 records the full flow. The system resumes unfinished computer setup, then Onboarding resumes the signed-in account’s first applicable unfinished choice. Told OS and Kit. T863 still covers which defaults persist on the machine.
- 2026-12-24T00:49Z checked: Record which screens run before and after sign-in, who owns them and where interrupted setup resumes.
- 2026-12-24T00:49Z done

## Result

D528 on main in 5ebf82c6c records setup through the first sign-in and where it resumes. The system handles the first administrator account. Later users start at personal setup. OS T863 covers which settings the computer keeps.

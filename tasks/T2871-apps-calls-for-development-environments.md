---
id: T2871
title: Apps' calls for development environments: make, change, and follow the first download
status: in-progress
owner: t2871-environment-calls
area: kit
created: 2026-12-31
updated: 2026-12-31T05:51Z
parent: T2867
---

## Goal

Terminal shows the first download of an environment, and Settings can make, change and remove environments, through the framework's own calls.

The base system's side is T2867: turning on development mode makes the first environment, whose image is downloaded at its first use, about 400 MB. Until it is there, opening a session is answered with "preparing".

What an app needs of `@rouge-kit/system`:
- the state of that download on each environment, with its progress and the reason when it failed
- "preparing" as an outcome that an app shows as progress, not as a fault
- the calls that make and change an environment, for Settings (T2726)

## Done when

- [ ] An app's environment says its setup: waiting, fetching with how far, ready, or failed with the reason
- [ ] A session on an environment whose image is missing gives an outcome of its own (preparing), not an error, and starts the download
- [ ] Create, Rename, SetFolders, Stop, Remove and Fetch can be called, and a refused folder names its path
- [ ] The stand-in for tests answers all of it, and apps can use it in their own tests
- [ ] Checked on both processors; the README, a change note, and Apps told

## Log

- 2026-12-31T05:48Z assigned: t2871-environment-calls
- 2026-12-31T05:48Z t2871-environment-calls: reading the interface (674a6b645f) and the service that answers it (c33f9bcfd1).
- 2026-12-31T05:51Z t2871-environment-calls: types and stand-in pushed to kit/t2871-environment-calls (a55c15238c) and sent to Apps with sample calls; tests, README and change note next.

---
id: T406
title: Two account providers and the protocol interfaces Mail needs
status: in-progress
owner: adapter interface agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:50Z
parent: T405
---

## Goal

Review the separation of account setup, mail protocols and Mail on this OS and other platforms. Use the two provider packages and a generic account as the example.

## Done when

- [ ] Report a minimal interface and the consequences of adapter updates or removal.

## Log

- 2026-12-22T03:50Z started
- 2026-12-22T03:50Z D92 establishes shared accounts and portable Mail and Calendar clients. Q209 leaves their common interface open. Separate a provider’s sign-in and discovery from reusable protocol workers and the app’s mailbox view.

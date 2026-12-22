---
id: T406
title: Two account providers and the protocol interfaces Mail needs
status: done
owner: adapter interface agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:56Z
parent: T405
---

## Goal

Review the separation of account setup, mail protocols and Mail on this OS and other platforms. Use the two provider packages and a generic account as the example.

## Done when

- [x] Report a minimal interface and the consequences of adapter updates or removal.

## Log

- 2026-12-22T03:50Z started
- 2026-12-22T03:50Z D92 establishes shared accounts and portable Mail and Calendar clients. Q209 leaves their common interface open. Separate a provider’s sign-in and discovery from reusable protocol workers and the app’s mailbox view.
- 2026-12-22T03:51Z Propose a portable account list and a mail session per authorized account. The host selects compatible workers per operation, so two providers and a manually configured account can share a protocol.
  - Keep pending work outside replaceable package data. Reopen compatible sessions on update, pause dependent operations on removal, preserve drafts and distinguish uninstalling Mail from removing an account.
  - Reviewed local specs only. No provider compatibility or runtime tests.
- 2026-12-22T03:51Z checked: Report a minimal interface and the consequences of adapter updates or removal.
- 2026-12-22T03:56Z done

## Result

Spec 19 separates provider setup from account IDs, sources and a versioned mail session. The proposal supports different protocols for reading and submission.

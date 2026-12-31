---
id: D260
title: Online accounts belong to the system, and an adapter gets only what it needs
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D564]
refines: [D500]
specs:
  - specs/19-adapters.md
---

# D260: Online accounts belong to the system, and an adapter gets only what it needs

Mail, Notes, Photos and Messages each keep their own library. What several apps need is kept by a small service of the person: online accounts, contacts and calendars. An adapter, the program that speaks with Google, Apple or a mail server, does not hold the account. It is given what it needs when it runs.

**Status:** decided by the owner on 2026-12-27, in task T1868. Nothing of it is built.

## Context

[D500](D500-account-providers-and-protocol-adapters.md) says that a person adds an account once and that several apps use it, through adapters. It left open who holds the account, and where contacts and calendars live.

## The options

1. **A library for each app, and a service for what is shared** (chosen).
2. **One library service for everything.** Only one sync engine to build, but one fault or one change touches every app.
3. **Contacts now, calendars later.** A calendar service would also own the changes made offline, and the Calendar app would ask it for each change.

## The owner's answer

> Yes. Online accounts will be owned by the system, which will provide only the necessary info to adapter when they run. Check [the reference app]'s plugin architecture for inspiration.

## Why

The first sentence of the owner's answer goes further than the question: an adapter is not trusted with the account. The owner gave no further reason. The question's reason for a service was that several apps need the same accounts, contacts and calendars.

## What it costs, and what follows

- **Nothing syncs while the person is signed out.** The service runs only while they are signed in, and its data is in their encrypted folder.
- **An app needs a permission for contacts and for calendars,** for each account.
- **An adapter hands changes to the app** and never opens its database ([D259](D259-an-apps-database-is-its-own.md)).

## Adapter lifetime

[D564](D564-adapter-process-lifetime.md) settles the process lifetime in T2081. The same app and source can reuse a process until idle. Each attempt gets a fresh channel.

## Open

- How to enforce access for each protocol (Q209) and which updates need a continuous connection (Q547). See the [access proposal](../specs/adapter-access.md).
- The design of the service for contacts and calendars. It is the least worked out part of this record, and nobody has tested it.
- Which apps get the contacts without being asked, if any.

## Links

- [Spec 19](../specs/19-adapters.md): accounts, sources and adapters
- [D503](D503-offline-protocol-adapters.md): how the adapters are delivered

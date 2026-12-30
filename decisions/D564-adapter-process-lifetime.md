---
id: D564
title: Reuse an adapter process for one app and source until idle
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D260]
specs:
  - specs/19-adapters.md
  - specs/adapter-access.md
---

# Reuse an adapter process for one app and source until idle

Keep an adapter process running between operations for the same app and source until it is idle. Each attempt gets a fresh channel, even when the process stays alive.

**Decided on 28 December 2026 by the owner in [T2081](../tasks/T2081-accounts-an-adapter-gets-only-what-it.md), option 2.**

## Context

An adapter speaks the protocol a provider uses. Mail might ask it for ten pages of changes from the Work mailbox. The system holds the account and gives the adapter only what it needs for each request. The question was what happens to the process between pages.

## Options considered

1. Start a fresh process for each operation. This clears its memory between pages. Measure the cost of repeated starts before considering reuse.
2. Keep the same process for this app and source until idle. It can retain data between calls and stay connected while waiting for updates. The owner chose this option.

## Why

The owner described the need for background updates in T2081 on 28 December 2026.

> More than that: some adapters might need to keep permanent connections (mail, file updates, calendar updates, etc), so we might need to keep them running in the background the whole time.

For example, a mail server may announce a new message on an existing connection. A process that exits after fetching the last page cannot keep listening on that connection.

## Costs and consequences

The process can remember data it received earlier. Mail needs separate processes for Work and Personal, even when both use the same provider. A second app needs its own process too. Closing a channel ends that attempt's access. It cannot erase what the process already saw.

Waiting for updates may take memory, power and network traffic even while no window is open. Which adapters need a continuous connection, how to recognize idle time and how the person controls background work remain open in Q547. Sign-out still ends sync.

## Relationship to earlier decisions

This resolves Q544 and refines [D260](D260-online-accounts-belong-to-the-system.md). The system still owns the account. [D503](D503-offline-protocol-adapters.md) governs how adapters ship. No earlier decision is superseded.

## Specifications

See [Accounts, sources and adapters](../specs/19-adapters.md) and [What an adapter gets for one operation](../specs/adapter-access.md).

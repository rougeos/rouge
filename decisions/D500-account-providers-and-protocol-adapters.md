---
id: D500
title: Account packages and reusable protocol adapters
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D260, D503]
refines: [D92, D149]
specs:
  - specs/17-first-party-apps.md
  - specs/18-settings.md
  - specs/19-adapters.md
---

# Account packages and reusable protocol adapters

Mail reaches reusable OS components for different protocols according to the accounts the user has configured. Apple and Google each have their own account integration package, with multiple accounts per provider wherever possible, and our future services use the signed-in system account without a second account setup.

**Status.** Decided as a direction on 2026-12-21 by the owner (T405). On 2026-12-22 [D503](D503-offline-protocol-adapters.md) settled delivery of the shared protocol components. The interfaces remain open.

## Context

[D92](D092-the-starting-set-of-first-party-apps.md) called for adapters, multiple libraries and a single account in Settings that can supply several apps. In discussing a separately updated Apple integration, the owner specified how Mail should reach its backends.

> We'll need a sort of adapter model, where we have OS bricks for differnet email protocols for example, and we can have the email app communicate with these other bricks depending on the configured accounts.

> Google will be another such package.

The owner also described the identity to use for our services and the scope of multi-account support.

> Down the road, we'll also build adapters for our own service, that will interact with the system signed in account, without needing to add a new account. Just like Apple does for the Apple ID on macOS

> As much as possible, we will also want to support multi-account for each provider.

## Options and rationale

The owner wanted to update integrations independently of the OS and to let Mail work with different protocols according to the configured accounts. The initial decision left open how shared protocol code would reach the machine. Both can expose the same interface to Mail.

## Consequences

The system needs to associate each account with the features and protocols it offers. One installed package can serve several accounts. Removing a work account must leave a personal account from the same provider usable.

Today [sign-in](../specs/26-account-service.md) is local and works offline. It opens the encrypted user folder. There is no online identity in that service. How our future services associate authorization with this account remains open (Q501).

Support for a particular service still needs verification. No provider API, process layout or permission grant follows from this decision.

The owner also identified Messages, Mail, Calendar, Notes, Music, cloud storage in Files and Photos as candidates for shared adapter support. Which parts they share remains open (Q209), as does the choice between a single Music app and separate clients (Q207).

## Relationship to earlier decisions

This refines [D92](D092-the-starting-set-of-first-party-apps.md) and [D149](D149-cloud-sync-for-apps.md). It leaves the delivery of Settings and Files in [D203](D203-how-our-apps-are-built-and-delivered.md) unchanged.

See the [app list](../specs/17-first-party-apps.md), [Settings proposal](../specs/18-settings.md) and [adapter proposal](../specs/19-adapters.md).

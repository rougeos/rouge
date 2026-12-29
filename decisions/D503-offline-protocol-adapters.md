---
id: D503
title: Signed protocol adapters with an offline copy in the image
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D500]
specs:
  - specs/17-first-party-apps.md
  - specs/19-adapters.md
---

# Signed protocol adapters with an offline copy in the image

Ship shared protocol adapters as signed Flatpaks from our registry. Include a baseline copy in the OS image so a new account can use the installed protocols before downloading updates.

**Status.** Decided on 2026-12-22 by the owner in T405, resolving Q500.

## Context

[D500](D500-account-providers-and-protocol-adapters.md) lets Mail use one protocol implementation for accounts from different providers. A fix to that implementation should reach every provider that uses it. Its delivery also determines what a new user can do without first contacting the registry.

## Options and rationale

The owner chose “Signed Flatpaks with an offline copy in the image” from three options.

- Installing signed packages on demand would require obtaining the first copy separately.
- Including the signed baseline makes it available at first use and allows independent updates.
- Building the implementations directly into the OS would tie changes to OS releases.

The selected option carries the same baseline and update benefits the owner described for core apps in [D191](D191-core-apps-start-in-the-image-as-flatpaks.md). It leaves online sign-in and access to remote data dependent on the provider.

## Consequences

The image carries the packages and their runtime dependencies. An update must work with the installed OS interfaces. The OS needs to verify which deployment it starts. T288 found that the per-user copy can win even when it is older than the image copy. Test both update and rollback, including the runtime.

This decision left the initial protocol list, permission grants, worker lifetime and account service interfaces open. [D564](D564-adapter-process-lifetime.md) later settled process reuse. Installing an adapter grants no account access by itself.

## Relationship to earlier decisions

This refines [D500](D500-account-providers-and-protocol-adapters.md) for shared protocol components. It leaves [D203](D203-how-our-apps-are-built-and-delivered.md) in place for Files and Settings. See the [app list](../specs/17-first-party-apps.md) and [adapter design](../specs/19-adapters.md).

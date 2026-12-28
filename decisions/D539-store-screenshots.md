---
id: D539
title: Serve Store screenshots through the registry
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/17-first-party-apps.md
---

# Serve Store screenshots through the registry

Serve screenshots through a registry endpoint. Until the endpoint exists, the Store may load a screenshot directly from its host when a person opens the listing, without asking first.

**Status** — Decided on 26 December 2026 by the owner in T893.

## Context

Catalogs can refer to screenshots on other servers. A request can reveal to the host which app someone is looking at.

## Options considered

Use only bundled artwork, ask before contacting the host, load directly, or serve copies through the registry.

## Why

The owner chose a registry endpoint and explicitly allowed direct loading while that work waits. No further reason was given.

## Consequences

During the interim, a host can see the request and network address. Offline pages must remain useful with local text and artwork. The registry will have to serve and refresh the pictures. Its endpoint and retention policy remain open.

## Relationship to earlier decisions

This sets the Store’s policy for screenshots. It leaves sandbox permissions and app installation unchanged.

## Specifications

See [Browsing the Store](../specs/17-first-party-apps.md#browsing-the-store).

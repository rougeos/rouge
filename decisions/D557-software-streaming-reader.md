---
id: D557
title: Read Software catalogs with our own streaming parser
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D538]
specs:
  - specs/17-first-party-apps.md
---

# Read Software catalogs with our own streaming parser

Software maintains a streaming reader for the local AppStream catalogs that Flatpak fetches. Software searches its own SQLite index.

**Decided on 27 December 2026 by the owner in T1003.**

## Context

Software needs to show which source offers a build, its full description and artwork. A background refresh competes for memory with the apps someone is using. The owner also asked how much work we could skip when only a few listings change.

## Options considered

- Use Flatpak search alone. It can combine matches across sources and leaves out details needed on the app page.
- Use the AppStream library in batches. In T1723 the results matched a full read of the same published catalog in two languages. Peak memory for that reader fell from about 432 MiB to 25 MiB.
- Maintain a streaming parser using existing compression and XML libraries. The trial reader used about 3 MiB. Those measurements exclude the app and the SQLite importer.

## Why

The owner chose the lower memory option and wants to be able to improve search independently of Flatpak.

## Consequences

We own the interpretation of listings. The trial exposed a developer package as an app and chose different translations in some cases. Check those differences against representative catalogs before shipping.

Skip a complete index whose inputs still match. [Flatpak’s refresh API](https://docs.flatpak.org/en/latest/libflatpak-api-reference.html#flatpak-installation-update-appstream-full-sync) reports changes per source and architecture. It supplies no list of changed components. A changed snapshot still needs one local pass. How much to rewrite in SQLite and how to deliver the reader are separate implementation questions.

## Related decisions and specification

This refines [D538](D538-store-sqlite-index.md) and supersedes no decision. See [Browsing Software](../specs/17-first-party-apps.md#browsing-software).

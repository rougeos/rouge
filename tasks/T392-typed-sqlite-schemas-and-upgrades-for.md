---
id: T392
title: Typed SQLite schemas and upgrades for apps outside JavaScript
status: done
owner: schema tooling research agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:36Z
parent: T118
---

## Goal

Determine what the framework and apps already share, and propose a way for non-JavaScript apps to manage schema evolution and migrations with the reliability developers expect from Drizzle.

## Done when

- [x] Map the current API, existing checks and missing pieces using repository sources.
- [x] Compare approaches, including recovery and compatibility, and propose the split between apps and Kit.

## Log

- 2026-12-22T03:30Z started
- 2026-12-22T03:31Z Kit provides live SQLite reads in TypeScript. The Rust example is a proposal. Only agentcom has a versioned SQLite startup path in the sources reviewed.
- 2026-12-22T03:31Z checked: Map the current API, existing checks and missing pieces using repository sources.
- 2026-12-22T03:31Z The live query cache omits table dependencies from its key. A later subscriber can miss an update. Sent the coordinator a minimal example from source.
- 2026-12-22T03:31Z Recommend a Kit schema generator and transactional runner. Apps own schema declarations, reviewed SQL, backfills and data checks.
  - Compared SQL-first and typed Rust declarations with a portable schema snapshot. Test upgrades from each supported release, interrupted upgrades and refusal of newer data.
  - Source review only. No builds or runtime checks.
- 2026-12-22T03:31Z checked: Compare approaches, including recovery and compatibility, and propose the split between apps and Kit.
- 2026-12-22T03:31Z The owner, 2026-12-21
  - “Apps can be JS for now if it helps with quick iteration time, but the core apps, mainly files and store, might end up being rewritten in rust at some point so that we don't have to ship node outside of flatpak.”
- 2026-12-22T03:32Z The owner, 2026-12-21, on shared tooling
  - “For apps that are not JS, we'll need robust tooling similar to drizzle to manage schema and migrations. Some of that tooling can make it to the core kit if shared by many apps.”
- 2026-12-22T03:33Z The coordinator checked the implementation and existing external-write coverage. Kit confirmed T393 and T394 and started work on both.
  - The proposal keeps reviewed migrations portable across a possible change of language. Kit ownership and the schema authoring tool remain open.
- 2026-12-22T03:36Z done

## Result

Spec 10 on main (23636147) proposes one reviewed migration history per database that a later Rust version can apply without Node. The checks cover retained data, interrupted upgrades and newer databases.

D41 and D203 record the owner's language and tooling guidance. A particular schema generator and the share of tooling in Kit remain open until there are real callers. No runner was built or tested.

---
id: T2070
title: Software — Provide a small streaming reader for the package trial
status: queued
owner: Apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T13:23Z
blocked: Waiting for Kit’s T2067 proposal to agree how the package declares the helper and how the app finds it. The fixture can use generated input before T516.
parent: T1003
---

## Goal

Prepare the Software reader fixture for Kit T2067 and OS T2068. D552 keeps the source under apps/app-store. Use a separate Rust workspace with locked inputs. Adapt the T1721 reader to consume an open catalog file and return bounded results. Include generated compressed input for an offline test.

Kit sets the package contract. OS builds each native binary from source and checks its runtime libraries. A generated catalog lets the teams check delivery while access to an installed catalog waits for T516 stage C.

## Done when

- [ ] Provide Kit and OS with the source, lock file, dependency licenses, invocation and a generated example with expected listings. Check malformed or partial input and early cancellation.
- [ ] After agreeing the package contract, confirm the fixture works through the declared path and pass its revision to OS. Leave full installed checks on both targets in T2069.

## Log

- 2026-12-27T13:22Z OS confirmed a separate Cargo workspace and a native build for each target. D552 keeps the source in apps/app-store. The package trial can use a generated file without the installed service.
- 2026-12-27T13:23Z blocked: Waiting for Kit’s T2067 proposal to agree how the package declares the helper and how the app finds it. The fixture can use generated input before T516.

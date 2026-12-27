---
id: T2228
title: Web view — Reopen the committed history in the original browser profile
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:11Z
parent: T503
---

## Goal

The WebPage proposal includes page.keep(). Cosmos needs to reopen its history after an app restart. In T2226 two profiles had the same article open in tab 3. Back led to different pages. Studio also had a Forward entry. A different link in Personal had yet to commit.

How can the browser associate a record with the committed visit and its position, then reopen it once in its original profile? Include a repeated address, a pending load and a tab closed while saving. The browser can discard obsolete tab references. This is a component design request for the web view round.

## Done when

- [ ] Describe how Cosmos keeps and restores the current visit, Back and Forward entries and profile, including the outcome of an unfinished request and how to avoid a duplicate navigation.
- [ ] Explain how to handle a missing profile, expired or incompatible record, and a save result that arrives after the page has closed. Identify what still needs an engine trial.

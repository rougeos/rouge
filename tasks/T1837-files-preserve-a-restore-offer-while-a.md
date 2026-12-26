---
id: T1837
title: Files — Preserve a restore offer while a folder is opening
status: queued
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:18Z
parent: T1709
---

## Goal

T1834 found that Files discards a restore offered during a failed Open. The stored visit survives, but there is no browser. Try a small correction in a private archive. A successful Open must still win.

Compare with Kit’s T1806 delivery rules. The injected order alone does not establish a fault on sign-in. Leave the preview and shared code unchanged.

## Done when

- [ ] Show recovery of the offered saved folder after a refusal and preserve successful Opens in either order. Check repeated offers, the next Open and quitting while the read is pending. Each launch gets one answer. No extra browser or claim on a closed window.
- [ ] Supply a minimal draft, a failing and passing replay, and limits on holding a restore. Identify which orders need desktop confirmation and recommend whether the draft belongs on main.

## Log

- 2026-12-26T23:17Z Kit reviewed ea42ca79e. Restore precedes Open if they arrive from the same desktop question. A second question can still return an offer while the first Open is unresolved. The initial request can also time out before the compositor knows the list.
  - Keep the correction local to Files. Preserve the existing desktop time limits.
- 2026-12-26T23:18Z Kit agreed to leave delivery and timing unchanged. T1839 will document that an app may receive an offer before finishing another launch. Files owns the correction. T1806 keeps the late activation fix and the installed check.

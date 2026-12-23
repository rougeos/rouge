---
id: T924
title: Notes — Limit summary reads during synchronous edits
status: queued
owner: Notes data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:59Z
parent: T496
---

## Goal

T923 found that a burst of ten edits reread 30,000 summaries in a library of 3,000 notes. The two readers already shared queries. A separate summary dependency could miss writes.

Try reading only the rows a list needs. Keep SQLite authoritative and keep the editor and list in sync at the next render. Use the real table dependency.

Work in isolation from the layout review. Leave the preview, schema and installed app unchanged.

## Done when

- [ ] Compare the current list query with a bounded read on generated small and large libraries. Record SQLite rows, latency and reader reuse inside and beyond the summary.
- [ ] Demonstrate immediate updates through scrolling, selection changes, a second writer naming only the notes table, a failed write and a retry. Report any Kit dependency or reason to reject the approach.

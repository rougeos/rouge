---
id: T2166
title: Software — Refresh an open app page when an update round leaves it waiting
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:49Z
parent: T851
---

## Goal

T2163 reproduced a missed update on a page that stayed open. An automatic round can skip that app without posting a job for it. The Updates list sees the next reading while the page keeps the old answer.

Use the existing local inventory reader after a newly completed group. Keep fresh receipts, individual jobs and restarts independent. Do not start a download or change a design.

## Done when

- [ ] Cover an unchanged group with no app job, a delayed first answer and duplicate or combined events. Show the failed case before the change and one fresh read afterward.
- [ ] Keep request and selection guards, restart advice, cleanup and the other Software suites intact. Check both known and missing readings. Name any silent changes that need another trigger.

## Log

- 2026-12-27T18:49Z started

---
id: T1476
title: Notes — Protect a deferred manual retry from another editor
status: in-progress
owner: Notes data agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:33Z
parent: T978
---

## Goal

Compare ordinary Retry with the private T1289 save at sign-out. Check a note edited by two readers when the first cannot write temporarily and the second changes or removes its original. Determine if the delayed action could replace a newer edit.

## Done when

- [ ] Use real generated local databases privately and only the existing nonvisual controller. Cover the last rejected text, repeated attempts, edits after refusal and an older callback when changing selection. Compare independent reads. Separate supported edits from synthetic replacement cases.
- [ ] Replay on the reviewed Notes revision. Identify the smallest reachable data loss or show why the current logic is safe. Leave previews, the live account and the separate recovery file decision alone.

## Log

- 2026-12-24T13:33Z started

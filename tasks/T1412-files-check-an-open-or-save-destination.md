---
id: T1412
title: Files — Check an Open or Save destination after its folder moves
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:09Z
parent: T659
---

## Goal

Review what an already open dialog does if another Files window renames its parent folder, moves it to Trash or puts a different folder in its place. Use generated documents, including a Save with a new name and an existing name.

Compare with the earlier checks for a single changed file. Keep the question about changes after handoff in T929 separate.

## Done when

- [ ] Record what the existing controller actually submits before and after the folder changes. Compare Open, Save, Replace and a new-folder action with an unchanged control. Check the draft, selection and original disk contents.
- [ ] Give a reproducible example of any incorrect submission or lost draft. Distinguish controlled responses from the live portal. No changes to delivery, the dialog design or the policy for granting access.

## Log

- 2026-12-24T11:09Z started

---
id: T1049
title: Files — Check what Back and Forward select after a replacement
status: in-progress
owner: Files history agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:09Z
parent: T117
---

## Goal

T1042 found that returning to a measured entry through history could highlight a new file with the old name and record that new identity for the next launch. Check ordinary Files history on its own.

Compare the rules in D517 for reopening with the live window. Use only generated entries. Find the narrowest way to keep the original evidence without a second large selection read or a change to ordinary folder navigation.

## Done when

- [ ] Use the actual browser controllers, SQLite and native identity checks. Reproduce Back and Forward from ordinary visits, including when the file is edited in place, replaced by an equal-sized file or a folder, missing, or in a changed parent.
- [ ] Record the first visible selection, the saved proof and restart. Separate ordinary timing from delays deliberately introduced in the test. Include mixed selections and a raw name.
- [ ] Compare a guarded history visit with the current behavior. Report the cost on a large selection, any extra reads and the limits for unconfirmed entries. Keep policy and tracked app code unchanged in this trial.

## Log

- 2026-12-23T21:09Z started

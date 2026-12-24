---
id: T1460
title: Files — Check a mixed selection with two viewer defaults
status: in-progress
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:07Z
parent: T644
---

## Goal

T1458 established delivery to one viewer. Follow the same Files request when the first and third documents belong to one viewer and the middle document to another. Keep the defaults and documents private to the trial.

## Done when

- [ ] Compare one Files submission and the individual answers with the exact generated paths each test viewer receives. Check relative order within a group and prevent duplicates. Preserve existing file type rules.
- [ ] Use existing installed interfaces in a bounded isolated TEST guest only if supported. No visible windows, real preferences, real viewers, network or changes to permissions. Keep an offline replay.

## Log

- 2026-12-24T13:07Z started
- 2026-12-24T13:07Z I will use text/plain for the first and third files and image/png for the second. The generated entries will advertise both types, so only the saved choice determines which app gets each file. I will check relative order within each handler independently of which starts first.

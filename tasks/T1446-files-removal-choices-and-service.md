---
id: T1446
title: Files removal choices and service support
status: in-progress
owner: Files removal agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:36Z
parent: T771
---

## Goal

Check how the current removal controller distinguishes uncertain size from permission to remove saved data. Keep the question and the two choices for a capable service.

## Done when

- [ ] Compare the actual sender with a capable fake, including missing and zero sizes, running apps and an unavailable list.
- [ ] Keep confirmation explicit and keep the current service from advertising an unsupported operation. Report any decision that needs the owner before making it.

## Log

- 2026-12-24T12:35Z started
- 2026-12-24T12:36Z D520 requires an explicit choice. The Files spec keeps deleting data unavailable until the service supports it. The current sender refuses deletion but its question advertises it when the data record is missing. The fake models a capable service, including unknown and zero sizes.
  - The requested base also includes the newer cross-window installation checks. I will preserve them and test both senders on that base.

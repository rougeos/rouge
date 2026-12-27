---
id: T2170
title: Accounts — Read and change additional languages and regional formats
status: in-progress
owner: apps-disk-queue
area: kit
created: 2026-12-27
updated: 2026-12-27T19:01Z
parent: T2144
---

## Goal

Integrate the two optional fields in OS T172 with the account reader and Change. Keep the saved language order, and distinguish a reset from an omitted edit. Use the same examples as T1607.

Kit and OS requested this with T2144 in OS group 14. Check the service contract and generated calls here. The Settings screen and installed sign-in are separate.

## Done when

- [ ] Read the optional fields with the new service and keep older records usable. Check language order, a distinct format locale and resets, including in the generated service.
- [ ] Compare the exact account and Change fields and shared examples with the OS candidate. Rerun the account and watcher suites, document the API and give Kit and OS the combined branch for review.

## Log

- 2026-12-27T19:01Z started

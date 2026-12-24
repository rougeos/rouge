---
id: T1274
title: Store and Settings — Rehearse a read-only check on the updated system image
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:18Z
parent: T851
---

## Goal

Prepare a separate read-only check for an image with T516. Keep the scheduled T931 List and Access check untouched. Follow the first reading through the actual Store and Settings controllers and check what a later reading replaces.

Use generated replies and existing OS examples in a private trial. No installed session, screen, remote deployment, live app service, account changes or requests to the network. Keep logs free of app names, paths, installation IDs and job IDs.

## Done when

- [ ] Prove the only service calls are local List and Watch. Bound the number and duration of requests and close all subscriptions. Distinguish an unsupported method on an earlier image, an absent service, Busy, and a complete empty reply.
- [ ] Compare the current job count, setting and installation coverage against the controlled inputs. Handle unreadable fields, changed jobs and disconnects without inventing state. Supply a short replay and state what still requires the image.

## Log

- 2026-12-24T06:15Z started
- 2026-12-24T06:15Z Preparing a separate rehearsal with one unselected Store inventory and two independent Watch readers, one per app. Checking local method and parameter bounds, unsupported earlier image, service absence and Busy. The earlier T931 check stays unchanged.
- 2026-12-24T06:18Z Seventeen private cases passed with the six recorded T516 examples and generated variations. The 16 reachable sockets received 16 List and 32 Watch calls, with 48 closures. The absence control reached no socket. Store maps Busy and unsupported Watch to unknown, while the transport and Settings distinguish them. Complete and incomplete empty inventories remain separate.

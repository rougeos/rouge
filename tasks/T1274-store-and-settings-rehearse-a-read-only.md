---
id: T1274
title: Store and Settings — Rehearse a read-only check on the updated system image
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:20Z
parent: T851
---

## Goal

Prepare a separate read-only check for an image with T516. Keep the scheduled T931 List and Access check untouched. Follow the first reading through the actual Store and Settings controllers and check what a later reading replaces.

Use generated replies and existing OS examples in a private trial. No installed session, screen, remote deployment, live app service, account changes or requests to the network. Keep logs free of app names, paths, installation IDs and job IDs.

## Done when

- [x] Prove the only service calls are local List and Watch. Bound the number and duration of requests and close all subscriptions. Distinguish an unsupported method on an earlier image, an absent service, Busy, and a complete empty reply.
- [x] Compare the current job count, setting and installation coverage against the controlled inputs. Handle unreadable fields, changed jobs and disconnects without inventing state. Supply a short replay and state what still requires the image.

## Log

- 2026-12-24T06:15Z started
- 2026-12-24T06:15Z Preparing a separate rehearsal with one unselected Store inventory and two independent Watch readers, one per app. Checking local method and parameter bounds, unsupported earlier image, service absence and Busy. The earlier T931 check stays unchanged.
- 2026-12-24T06:18Z Seventeen private cases passed with the six recorded T516 examples and generated variations. The 16 reachable sockets received 16 List and 32 Watch calls, with 48 closures. The absence control reached no socket. Store maps Busy and unsupported Watch to unknown, while the transport and Settings distinguish them. Complete and incomplete empty inventories remain separate.
- 2026-12-24T06:19Z Added the empty installation control and exercised nine rejected dispatch shapes without opening another connection. Two bounded runs produced identical count-only results. All 51 connections closed across 17 reachable cases. The eighteenth was absent.
  - The five-job Watch gave way to one interrupted job, one completed job and an empty list. Missing installation proof and unknown image coverage stayed distinct. A disconnect cleared both readings. Actual image activation, caller access and the final Kit conversion remain untested. Replay and limits in build/t1274/README.md.
- 2026-12-24T06:19Z checked: Prove the only service calls are local List and Watch. Bound the number and duration of requests and close all subscriptions. Distinguish an unsupported method on an earlier image, an absent service, Busy, and a complete empty reply.
- 2026-12-24T06:19Z checked: Compare the current job count, setting and installation coverage against the controlled inputs. Handle unreadable fields, changed jobs and disconnects without inventing state. Supply a short replay and state what still requires the image.
- 2026-12-24T06:20Z The coordinator repeated the rehearsal and compared all 18 filtered results byte for byte. All 51 successful connections closed. The nine guard cases reached no service.
  - This check deliberately uses short deadlines and isolated sockets. It cannot say how fast an installed service on the image will answer.
- 2026-12-24T06:20Z done

## Result

Rehearsed 18 cases through three mounted controllers, using six OS examples and generated variations. Received 17 List and 34 Watch calls. No other method reached a socket.

An unsupported Watch, Busy, a missing service and an empty result stayed distinct in the readout. The Store itself reports some failures as unknown. T931 is unchanged. Actual image behavior remains to check.

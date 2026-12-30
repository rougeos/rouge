---
id: T2356
title: Dev environments: links between apps and environments, and the commands of a linked app
status: in-progress
owner: t2356-links
area: os
created: 2026-12-28
updated: 2026-12-30T06:05Z
parent: T826
---

## Goal

The commands of a linked app run inside its environment, never on the computer (D432, D457).

It waits for dev mode's switch, the environments and the service that answers for host commands.

## Done when

- [ ] A linked app's command runs in the environment; every other caller is refused
- [ ] Taking a link away closes what is open
- [ ] A link follows a rename and a restart

## Log

- 2026-12-28T23:43Z From T2352's tests, for the grant (specs/43 section 3): when the right of an administrator is taken, the account service takes the grant away in the same change.
  - The helper does not go by the person's own file alone, which follows a moment later. A test holds the change half-way and asks for a command then.
- 2026-12-30T04:21Z assigned: t2356-links
- 2026-12-30T04:21Z started
- 2026-12-30T04:23Z started
- 2026-12-30T04:24Z Calls for the desktop and Settings are settled: Link, Unlink, Links, Requests, Answer, Dismiss.
- 2026-12-30T05:09Z A linked app's commands run in its environment and it gets the folders; tried with real containers, not yet on an image. An image and accounts run of base/env-links is started.
- 2026-12-30T05:11Z The first part is written and read: a linked editor's commands run inside the environment, in its folder, and stop when the link is taken away. Tried with real containers, not yet on an image. Three repairs before it lands, then two outside readings. The desktop's and the apps' interface is out.
- 2026-12-30T05:48Z Review repairs made: the bus service only passes a command on, linked folders are mounted by descriptor, a limit per app. Unit tests and the engine test pass on a build machine; the image run of the first form is still building, so nothing is pushed yet.
- 2026-12-30T05:49Z The three repairs are made and tested on a build machine. Two outside readers have the change now. Its first check on an image is still building.
- 2026-12-30T06:01Z Both outside readings are in and the change needs another round, so it comes with image 33 instead of 32. The calls that Settings and the apps use stay as they are.
- 2026-12-30T06:05Z Working through the two readings: a smaller shape for running a linked app's command, one lock for links, limits in the service that hears apps.

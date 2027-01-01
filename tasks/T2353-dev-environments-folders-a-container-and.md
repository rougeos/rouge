---
id: T2353
title: Dev environments: folders, a container, and an engine that sees only those folders
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
parent: T826
---

## Goal

With dev mode on, a person has named environments, made in Settings. The first one makes itself.

It waits for dev mode's switch and for the network of each person's apps (T2143). Which image an environment starts from is open.

## Done when

- [x] The engine of an environment sees only the folders of that environment
- [x] Engine and containers are in the person's own network; without it nothing starts
- [x] Rename, change folders, stop and remove work; removing keeps the folders
- [ ] An app can list the environments and what runs in them

## Log

- 2026-12-29T10:33Z started
- 2026-12-29T10:52Z The first piece is written: a command that makes, runs, stops, lists and removes an environment, its engine seeing only the environment's folders in the person's network. Its test against real Podman is running.
- 2026-12-29T12:17Z The first piece is built and tested on a Linux machine against real rootless Podman, and its element builds. It is a local commit for the coordinator to read. Rename, changing folders and the interface for apps are the next pieces.
- 2026-12-29T12:19Z The first piece is written, read and right: environments with a name, an image and folders, made and used by a command. The engine of each sees the system and that environment's folders, nothing else of the person's, and does not start without the person's network.
  - Tried with real containers on a build machine, not on an image yet. Next: the engine gets a user namespace of its own, and then it goes with the image after 27.
- 2026-12-29T13:16Z The engine has a user namespace of its own and uses the person's network. Containers with a network of their own now start and reach each other by name. Tried on a Linux machine; local, not pushed.
- 2026-12-29T13:49Z A start that fails now costs one try and rouge-env says why. Image 27's head is merged in. Tests pass on a Linux machine; no image build; local for the coordinator to read.
- 2026-12-29T13:50Z Each environment has a container engine of its own that sees only its folders and has a user namespace of its own. Containers with networks of their own work in it, as compose projects need. A start that fails says why.
  - It is in the twenty-eighth joint branch. Renaming, changing folders and ending an idle engine come next.
- 2026-12-29T14:40Z Rename, other folders, an engine that ends without containers, dev mode off and a new network: written; all 17 rows of the engine test pass in a Linux machine (arm64). Local commit, not pushed.
- 2026-12-29T14:50Z Rename, other folders, an engine that ends five minutes after its last container, and an end at once when dev mode goes off: read and in image 29. A call that comes while the engine ends is not lost.
  - Both outside readers get the service now, before its first piece goes to main with image 28.
- 2026-12-29T15:41Z Review points repaired; the engine test's 25 rows pass in a Linux machine (arm64). Local commits, not pushed.
- 2026-12-29T15:44Z Two outside readings are judged; what was right is repaired. The first piece is in image 28, the second (the engine ends when nobody uses it, and starts again at the next command) in image 29.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-31T04:34Z checked: The engine of an environment sees only the folders of that environment
- 2026-12-31T04:34Z checked: Engine and containers are in the person's own network; without it nothing starts
- 2026-12-31T04:34Z checked: Rename, change folders, stop and remove work; removing keeps the folders

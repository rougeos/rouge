---
id: T2353
title: Dev environments: folders, a container, and an engine that sees only those folders
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T10:52Z
parent: T826
---

## Goal

With dev mode on, a person has named environments, made in Settings. The first one makes itself.

It waits for dev mode's switch and for the network of each person's apps (T2143). Which image an environment starts from is open.

## Done when

- [ ] The engine of an environment sees only the folders of that environment
- [ ] Engine and containers are in the person's own network; without it nothing starts
- [ ] Rename, change folders, stop and remove work; removing keeps the folders
- [ ] An app can list the environments and what runs in them

## Log

- 2026-12-29T10:33Z started
- 2026-12-29T10:52Z The first piece is written: a command that makes, runs, stops, lists and removes an environment, its engine seeing only the environment's folders in the person's network. Its test against real Podman is running.

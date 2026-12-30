---
id: T2356
title: Dev environments: links between apps and environments, and the commands of a linked app
status: in-progress
owner: t2356-links
area: os
created: 2026-12-28
updated: 2026-12-30T04:24Z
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

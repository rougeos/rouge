---
id: T309
title: Account service: the caller check through the shared crate
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-29T19:01Z
---

## Goal

The account service checks its callers through the shared crate (os/peer) instead of its own code.

T213 left this for after the crate's outside readings, which it has now had twice. Until it is done there are two implementations of 'who is calling' on the image, and a fix to one does not reach the other.

It changes a service that holds every person's keys, so it lands with the account suite and both outside readings of the change.

## Done when

- [ ] The account service's caller checks go through os/peer; its own copy is deleted
- [ ] The accounts suite and the stress test pass unchanged; both outside readings of the diff ruled on

## Log

- 2026-12-29T19:01Z started
- 2026-12-29T19:01Z Started: reading the last two caller reads of the account service against os/peer.

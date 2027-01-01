---
id: T3073
title: Flatport: every account's source names its collection
status: in-progress
owner: agent-collection
area: os
created: 2027-01-01
updated: 2027-01-01T18:01Z
parent: T2890
---

## Goal

Flatport's repository has a name of its own now, org.flatport.Stable, which each app and its list carry. A source that knows this name takes only what was published for it.

The published description of the source has the name. The one in our image does not, and our script and our service, which write and check the source in every account, do not know it yet.

Flatpak may treat the signature of the list otherwise once a source has such a name. Both signatures, the apps' and the list's, stay required.

## Done when

- [ ] A new account and one from before both have the name after an update, and install and update from Flatport
- [ ] An app or a list without the name is refused, shown by a test
- [ ] The signature of the list is still required, shown by a test

## Log

- 2027-01-01T15:59Z The Flatport side tried it with Flatpak 1.18.1: a source added with the name keeps both signatures required, the apps' and the list's. Our service's check can stay as it is; to be shown again with our own Flatpak.
- 2027-01-01T18:00Z assigned: agent-collection
- 2027-01-01T18:01Z started

---
id: T3037
title: Software: say that a source is still loading, not that it is unavailable
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T11:17Z
parent: T3028
---

## Goal

In a new account, Software says “Some app sources are unavailable.” while the list of apps from Flathub is still on its way.

Seen on the M1 Air with image 39, 2027-01-01: the sentence stood there at 11:13, and the list had arrived at 11:13:53.

The apps service already says why a source has no list: it is being fetched, there is no network, it failed, or the network is metered. Software does not read that.

Software is to say what is true:

- While a list is being fetched: that more apps are loading.
- With no network, or after a failure: what is wrong, and what to do.

When the list arrives, the apps appear and the sentence goes away by itself.

## Done when

- [ ] A test gives each of the service’s reasons, and the sentence fits it
- [ ] The apps of a source that arrives late appear without a press, and the sentence goes
- [ ] Seen on an installed image, in a new account

## Log

- 2027-01-01T11:17Z started: An agent works on it, on a branch of its own from main. It does not wait for the design of Open (T3034).

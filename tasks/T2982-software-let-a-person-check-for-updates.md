---
id: T2982
title: Software: let a person check for updates now
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T02:11Z
parent: T508
---

## Goal

Let a person ask Software to look for updates at once.

Found on TEST image 37 (T851). The service asks the sources once a day, and for the first time about two minutes after it starts. Reload rereads what the service already knows and does not ask the sources. A new version can stay unseen for up to a day, with nothing to press.

Automatic updates stay as they are. This adds a command for a person who knows that a new version is out.

## Done when

- [ ] Settle with OS which request asks every source again, what it may do on a metered connection, and how often it can be pressed.
- [ ] The owner has seen where the command is and what it says while it looks, when it finds nothing and when it fails.
- [ ] A newer build published while Software is open is offered after one press, on both processors in an installed image.

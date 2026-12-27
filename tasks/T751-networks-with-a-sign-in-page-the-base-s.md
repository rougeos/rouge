---
id: T751
title: Networks with a sign-in page: the base's half, noticing one and saying so
status: in-progress
owner: t-network-service
area: os
created: 2026-12-23
updated: 2026-12-27T18:09Z
---

## Goal

Hotel, airport and other networks that want a sign-in page first: the base notices such a network and tells the desktop, which opens the page in a window of its own and closes it once the machine is online.

The owner, 2026-12-23, on the review of Omarchy (T607, point 8): "Yes, like macOS."

The base's half is here: how a network that wants a sign-in is recognized, by whom, and how the desktop hears it and hears that it is over. The window is the desktop's half.

Two things are open. D113 allows time sync and OS updates before anyone signs in and does not name such a check (Q117): this task begins with the check while a person is signed in, and leaves the question alone. And the check asks a server on the internet: which one, and what it can learn from being asked, is written down before anything is built.

Not in the critical path.

## Done when

- [ ] A short page: how the check works, whom it asks and what that server learns, how the desktop hears the state
- [ ] On our image, a network that answers with a sign-in page is reported as such, and as online after the sign-in; seen in a test with a server of the test's own

## Log

- 2026-12-27T18:08Z started
- 2026-12-27T18:09Z assigned: t-network-service

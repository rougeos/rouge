---
id: T2443
title: Session: the message bus's own limits, chosen and measured
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T12:35Z
---

## Goal

The programs of a signed-in person's desktop talk to each other over one message bus. It starts with the limits its makers chose, which were made for other systems.

This task chooses ours: how much may wait, how many connections there may be, and how much memory the bus may use. Each value is measured with our desktop and its apps, so that nobody notices them in normal use.

It comes after the twenty-second joint branch.

## Done when

- [ ] The limits that the session's message bus starts with are written down, each with why it has that value
- [ ] The desktop, its services and ten open apps stay well below each of them, measured on an image
- [ ] A test on the image compares the running bus with that page

## Log

- 2026-12-29T12:35Z started
- 2026-12-29T12:35Z An agent measures what the bus holds with the desktop and ten open windows, chooses the limits and adds the test.
- 2026-12-29T12:35Z started

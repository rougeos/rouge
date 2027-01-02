---
id: T3175
title: Apps: the computer's own network address is refused at once, not after minutes
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T01:13Z
---

## Goal

An app cannot reach the computer's own network address; that is by design, each person's apps have a network of their own (D454).

Today nothing answers such a connection. A browser shows a white page for more than two and a half minutes before it says that the site cannot be reached (seen by Apps on image 43, run 53225950226).

An answer at once, no, says the same in an instant. First to be found out: where the connection ends today, and whether an answer can be given there without opening anything.

## Done when

- [ ] a connection from an app to the computer's own addresses, IPv4 and IPv6, fails within a second
- [ ] nothing new can be reached: the tests of the person's network pass as before

---
id: T3063
title: Software: a press on a search result is never lost while the list is drawn anew
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:51Z
parent: T851
---

## Goal

In two rehearsals with image 40 one press on a search result did not open the app’s page; the results stayed (53136253708, 53129667693). In five later runs with more written down the first press always worked. In three of these the row was replaced by a new one of the same place and size within 50 milliseconds of showing (53138564068).

Likely, not proved: a row that is built anew between the press and its release loses the press. A person would have to press twice.

Since desktop 91 a list stays while it is read again (T3037). Whether that settles it is the first thing to find out.

## Done when

- [ ] A test on the whole app presses a row, lets the results be read again, releases, and the page opens; seen to fail where the row is built anew
- [ ] Ten runs on an installed image from 41 on, one press each

---
id: T3173
title: Software: new versions in an app source are seen within about an hour, not a day
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T01:07Z
---

## Goal

The system asks each app source for its list again only once a day. An app that was published an hour ago can stay unseen until tomorrow.

Measured first: what it costs to ask when nothing has changed, in bytes and time, for Flatport and Flathub. If that is little, the system asks about once an hour while somebody uses Software or is signed in, never on a metered line and never by waking the computer.

Asked for by the lead coordinator on 2027-01-01, after a day of publishing to Flatport. Low priority: after images 45 and 46.

## Done when

- [ ] the cost of asking an unchanged source is known, for both sources
- [ ] the time between two looks is set from that, with the reason
- [ ] a metered line, battery and sleep are respected, as today

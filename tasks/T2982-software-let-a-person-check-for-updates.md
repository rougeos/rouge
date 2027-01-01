---
id: T2982
title: Software: let a person check for updates now
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T11:03Z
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

## Log

- 2027-01-01T10:48Z started: Designed together with T3034, on kit/t3034-open: both are on the same screens.
- 2027-01-01T10:51Z t3034-design: Software may already call Refresh for each source, which asks the source. The service does not ask again within five minutes of the last try, also after an offline one. The design says so plainly and OS is asked to let a press through.
- 2027-01-01T11:02Z t3034-design: Check for Updates is designed on kit/t3034-open at f92ef1dfb, with entries for found, up to date and no network. It is for the coordinator to look at first. Nothing lands.
- 2027-01-01T11:03Z Designed together with T3034 and shown to the owner there: a button on Updates and a row in the Software menu, with the time of the last check. What the service must allow for it is T3036.

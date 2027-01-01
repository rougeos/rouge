---
id: T3053
title: Software: an installed app's page says what the app may use
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:17Z
parent: T851
---

## Goal

Every installed app’s page says “Permission information is unavailable.” Seen with images 37 and 39, on both processors, for apps of both sources.

Read in the code, not yet watched: the apps service tells Software what an app asks for, and on purpose not what the person has answered; it marks that as not for Software. Kit’s reader does not know that mark and takes it for not known. Software then drops also what it did receive.

So the page is to show what the app asks for, and for the person’s own choices lead to Settings, where they are. Only where the service truly gives nothing does it say so.

The words and the place are a design for the owner.

## Done when

- [ ] The cause is seen in a test with the service’s real answer
- [ ] The owner says that the design is right
- [ ] Seen on an installed image, for an app that asks for much and one that asks for nothing

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.

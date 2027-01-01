---
id: T3107
title: Settings of our own apps: a call that opens the asking app's page, and Command-comma
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T20:02Z
parent: T3098
---

## Goal

An app's Settings command brings Settings forward at the app's own page (T3098, spec 18).

The app does not say who it is. A service of the desktop takes the call, reads from the system which app is asking, asks the compositor for the person's press as links do, and opens Settings there.

It waits for the owner's word on the proposal in spec 18.

## Done when

- [ ] An app in a sandbox opens its own settings, and no other app's, for the person's press; a name that the app writes is not taken
- [ ] A link from a sandbox, a browser's too, to an app's settings is refused
- [ ] Command-comma in an app of ours with settings opens them on our desktop; an app without settings has no such command

## Log

- 2027-01-01T20:02Z The plan is approved (T3098). It starts once desktop 94 is closed

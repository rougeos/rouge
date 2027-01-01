---
id: T3051
title: Software: after Remove, the app's page offers Install again
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:17Z
parent: T851
---

## Goal

Open an installed app from Library, press Remove… and confirm. The app goes, but its page has no Install button, even a minute later. Going back and opening the app again shows it. Seen twice, with image 39 on arm64, 2027-01-01.

The page is to offer Install as soon as the app is gone and a source still has it. Where no source has it, the page says so.

## Done when

- [ ] A test on the whole app shows Install after Remove, from Library and from Discover, and fails before the repair
- [ ] Seen on an installed image

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.

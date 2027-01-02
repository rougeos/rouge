---
id: T3155
title: Settings: an environment's whole page, with Restart, Reset and Remove
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:19Z
parent: T3153
---

## Goal

One round for everything on the page of a development environment, in place of a question for each piece.

The owner, 2027-01-01, on Reset: "we probably want to persist the user's home in the dev env, so that they can reset the env and still keep their brew software + config."

The owner, 2027-01-01, on another page of Settings: "I can't review this in isolation, I need to see the real settings around, and the flow to get here." and "To busy, too much text, too many fonts."

It brings together:

- T2987: an environment that is being downloaded or prepared
- T3016: Restart, when its folders have changed
- T3041: Remove, which takes the environment's home with it
- T3153: Reset, which makes the system new and keeps the home and Homebrew
- T3152: an environment with no shared folders

Cosmetic changes to those pieces are asked here, and no longer in their own tasks.

## Done when

- [ ] The owner has seen the page in the whole Settings window, with the way to it, and said that the design is right
- [ ] Downloading, Restart, Reset and Remove stand on it, each with its question where something is lost
- [ ] Built over the service's real calls, and seen on an installed image on both processors

## Log

- 2027-01-02T00:19Z The owner, 2027-01-01: “We also need a button in the settings to rebuild an env.”
  - It is the same act as Reset in T3153: the system is made new, the home and Homebrew stay. So the page has one button for it, named Rebuild.

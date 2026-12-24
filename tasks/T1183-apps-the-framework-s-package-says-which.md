---
id: T1183
title: Apps: the framework's package says which steps it serves
status: queued
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T05:27Z
parent: T427
---

## Goal

The framework's package says which steps it serves, so that the App Store can refuse an app before the download instead of after it.

Kit's half is ready on its branch (kit/t427-step-in-metadata, 2e8acedff): each app's metadata ends with a group [Rouge Framework] and needs=1.0. A small command of Kit's, kit/packages/cli/interface/serves.mjs, prints the value for the framework's side, today 1.0-1.0.

It starts when Kit's commit is on main and the desktop's pin has moved to it.

## Done when

- [ ] The framework's extension, built by its element, has the group with serves= from Kit's command, run on the commit it is built from
- [ ] The group is still there in the first real app and in the framework after our delivery elements have exported them, read from the source as an installer reads it
- [ ] The service refuses nothing for a missing needs until every app in the source has been packaged again; a test holds that order

## Log

- 2026-12-24T05:27Z The third item stays open here: that the service refuses nothing for a missing needs until every app has been packaged again is a rule of the branch that installs (T516).
  - DL1 holds the source's side of it: it fails while an app on the framework does not say what it needs.

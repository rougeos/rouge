---
id: T1183
title: Apps: the framework's package says which steps it serves
status: done
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T19:01Z
parent: T427
---

## Goal

The framework's package says which steps it serves, so that the App Store can refuse an app before the download instead of after it.

Kit's half is ready on its branch (kit/t427-step-in-metadata, 2e8acedff): each app's metadata ends with a group [Rouge Framework] and needs=1.0. A small command of Kit's, kit/packages/cli/interface/serves.mjs, prints the value for the framework's side, today 1.0-1.0.

It starts when Kit's commit is on main and the desktop's pin has moved to it.

## Done when

- [x] The framework's extension, built by its element, has the group with serves= from Kit's command, run on the commit it is built from
- [x] The group is still there in the first real app and in the framework after our delivery elements have exported them, read from the source as an installer reads it
- [x] The service refuses nothing for a missing needs until every app in the source has been packaged again; a test holds that order

## Log

- 2026-12-24T05:27Z The third item stays open here: that the service refuses nothing for a missing needs until every app has been packaged again is a rule of the branch that installs (T516).
  - DL1 holds the source's side of it: it fails while an app on the framework does not say what it needs.
- 2026-12-24T07:30Z checked: The framework's extension, built by its element, has the group with serves= from Kit's command, run on the commit it is built from
- 2026-12-24T07:30Z checked: The group is still there in the first real app and in the framework after our delivery elements have exported them, read from the source as an installer reads it
- 2026-12-24T07:30Z On main with the desktop's pin (T1240): the framework says serves 1.0-1.0, each app on it needs 1.0, and DL1 reads both from the source's list before a download.
  - The third item is the rule of the branch that installs (T516).
- 2026-12-29T19:01Z checked: The service refuses nothing for a missing needs until every app in the source has been packaged again; a test holds that order
- 2026-12-29T19:01Z Shown on main: the framework's package says its steps (test row DL1), and the apps service's own test holds that nothing is refused for a missing word.
- 2026-12-29T19:01Z done

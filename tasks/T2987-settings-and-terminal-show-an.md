---
id: T2987
title: Settings and Terminal: show an environment that is already being prepared
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T02:35Z
parent: T2986
---

## Goal

Show in Settings and Terminal that a new environment is already being downloaded.

The owner asked on 2026-12-31 to prepare an environment as soon as it is created (T2986). The system then starts the download by itself. Terminal’s wait for a first download (T2872) should follow one that already runs.

Read in desktop 88, not tried:

- Settings shows nothing of a download in its list of environments or on an environment’s page.
- Terminal shows progress only after the person pressed. Before that it says “The first shell needs a download.”, also while the download runs.

## Done when

- [ ] Settings shows an environment that is being prepared, with its progress, and says why when it failed, with a way to try again.
- [ ] Terminal shows a download that already runs before the person presses, and one press then follows it to the shell.
- [ ] On a metered connection both say that the download waits for the first use.
- [ ] The owner has seen both, and they are checked on an installed image with T2986.

## Log

- 2027-01-01T02:34Z OS settled what the system reports (T2986, for image 38 or 39). A running download comes with its bytes. A failed one gives its reason. A download held for a metered connection stays waiting, with the new reason metered. Waiting without a reason is an environment that nobody has started.
  - A press in Terminal starts the download on any connection.
  - With no network at the creation it says failed, no network. The system tries again at the next sign-in or the next time environments are asked for.
- 2027-01-01T02:35Z Kit gives the apps isMetered on a waiting environment in desktop 89. Desktops up to 88 read the new reason without harm. So this builds on 89: Settings can say that it waits for a connection that is not metered, with a button that downloads anyway.

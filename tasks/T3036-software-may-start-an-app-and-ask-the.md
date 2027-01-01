---
id: T3036
title: Software may start an app, and ask the sources again after a failure
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T17:00Z
parent: T3034
---

## Goal

Software is to offer Open where Install stood (T3034), and to check for updates when a person asks (T2982). Read in the code, not tried:

- Software runs in a sandbox and can start no app. The apps service has no call for it.
- List says that an app runs, but not whether the installed build has a window to open.
- A Refresh is not made within five minutes of the last try, also when that one failed for want of a network.

Asked for:

- A call that Software alone may make, naming the app and the installation, with the person’s press. It brings a running app’s window to the front, or starts the app, and says if it failed. The question at the first start stays as it is.
- In List: whether the app has a window to open, with a value for not known. Or the same for Files and the other apps of the image, which List does not have.
- A Refresh that a person asks for is made at once after one that failed.

It waits for the owner’s yes to the design. Nothing is to be built before.

## Done when

- [ ] The form of the call and who may make it are agreed with Apps
- [ ] Software opens an installed app and brings a running one to the front, on both processors
- [ ] A press on Check for Updates after the network came back asks the sources

## Log

- 2027-01-01T17:00Z From the design of Open (T3034): the answer to whether an app has a window has to be there before Software draws the app's page. If it arrives after, Open appears where Remove stood and Remove moves down on every opening of the page.

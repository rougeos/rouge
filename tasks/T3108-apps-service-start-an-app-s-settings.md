---
id: T3108
title: Apps' service: start an app's settings page, and read what it describes
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T21:22Z
blocked: Apps to be told how the page gets the app's folder, before it is built
parent: T3098
---

## Goal

Settings shows the settings of our own apps (D578; specs/18-settings.md, "Settings of our own apps"). The base system gives the two parts that Settings cannot do itself.

A small program of the image starts the page's command of one app. It chooses the copy that an ordinary start of the app would take, checks that the app is one of ours, and runs the one command that the app's description names, with none of the app's extra rights.

The service for apps reads each app's description when the app is installed, in a process of its own and within limits, and gives all of them to Settings in one call.

The pilot is Terminal's text size. For image 45 or later.

## Done when

- [ ] The page's process has no network, no devices, no environments and no folder but the app's own, shown on an image
- [ ] The page comes from the same build as the app that would open, also with a newer copy in the account and after that copy is removed
- [ ] A description that is too large, broken or names another command is refused, and the image's build stops at a bad one of its own apps
- [ ] Settings gets the descriptions of all our apps in one call, without starting any of them
- [ ] Terminal's text size is changed through it on an installed image

## Log

- 2027-01-01T21:19Z The form is written for the apps coordinator's answer: the description in an app's package, one call that gives Settings all of them, and how a page's process is started and ended.
  - One thing is simpler than proposed: a description names no command. Every app's page has the same fixed one.
- 2027-01-01T21:20Z started
- 2027-01-01T21:20Z The form is agreed with the apps coordinator and an agent builds it. First comes the question whether the sandbox leaves the app's own folder writable.
- 2027-01-01T21:22Z started
- 2027-01-01T21:22Z First step: Flatpak's --sandbox alone leaves the app's folder out. Seen in a local run with our patched Flatpak. Giving that one folder to the sandbox with an option Flatpak already has worked there. Waiting for the coordinator and Apps before building.
- 2027-01-01T21:22Z blocked: Apps to be told how the page gets the app's folder, before it is built
- 2027-01-01T21:22Z started
- 2027-01-01T21:22Z The coordinator agreed the way to give the page the app's data folder. Building the reader and the starter. The Done-when row with a newer copy in the account waits in part for T2312.

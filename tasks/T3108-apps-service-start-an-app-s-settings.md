---
id: T3108
title: Apps' service: start an app's settings page, and read what it describes
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T06:57Z
parent: T3098
---

## Goal

Settings shows the settings of our own apps (D578; specs/18-settings.md, "Settings of our own apps"). The base system gives the two parts that Settings cannot do itself.

A small program of the image starts the page's command of one app. It chooses the copy that an ordinary start of the app would take, checks that the app is one of ours, and runs the one command that the app's description names, with none of the app's extra rights.

The service for apps reads each app's description when the app is installed, in a process of its own and within limits, and gives all of them to Settings in one call.

The pilot is Terminal's text size. For image 45 or later.

## Done when

- [x] The page's process has no network, no devices, no environments and no folder but the app's own, shown on an image
- [x] The page comes from the same build as the app that would open, also with a newer copy in the account and after that copy is removed
- [x] A description that is too large, broken or names another command is refused, and the image's build stops at a bad one of its own apps
- [x] Settings gets the descriptions of all our apps in one call, without starting any of them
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
- 2027-01-01T22:19Z Image tests for the settings pages written (F40, 23 checks); run on a stand-in of the image in the build machine, 21 pass as written, the two that ask about the first start need the image. Each check but the clean-up seen failing once. Not run in an image: nothing pushed.
- 2027-01-01T22:22Z started
- 2027-01-01T22:24Z unblocked
- 2027-01-01T22:57Z The apps element built with BuildStream, its tests included. Committed on the work branch, not pushed; ready for the coordinator's reading.
- 2027-01-01T22:59Z Built and read by the coordinator: the service gives what each of our apps says of its settings, and a small starter runs an app's settings page with that app's data folder and nothing else.
  - Its own tests pass (235 and 3), and its 23 checks on a stand-in of the image.
  - Next: a run on a built image, and two outside readings. It joins image 45.
- 2027-01-01T23:17Z Review points repaired, on the work branch, not pushed. Tests and source checks pass on the merged tree; not yet run in an image.
- 2027-01-01T23:18Z Two outside readings are in and their review points are repaired (700a9c4f73). Run 53215136108 tries it on a built image, joined with image 44.
- 2027-01-02T01:29Z The run on an image (53215136108) is read: of the 23 points of the settings pages, 22 pass.
  - The one that does not expected no socket at all in a page's sandbox. Flatpak gives every sandbox one, to read the list of trusted certificates. It gives no way to the person's files or to the network. The test and the text say so now.
  - It is in the branch of image 46, whose own run repeats it.
- 2027-01-02T06:57Z checked: The page's process has no network, no devices, no environments and no folder but the app's own, shown on an image
- 2027-01-02T06:57Z checked: The page comes from the same build as the app that would open, also with a newer copy in the account and after that copy is removed
- 2027-01-02T06:57Z checked: A description that is too large, broken or names another command is refused, and the image's build stops at a bad one of its own apps
- 2027-01-02T06:57Z checked: Settings gets the descriptions of all our apps in one call, without starting any of them
- 2027-01-02T06:57Z On main with images 46 and 47 (fa61d2fd1a). All 23 points of the settings pages pass on the image (F40).
  - Left: Terminal's text size changed through it on an installed image. That waits for Terminal's page.

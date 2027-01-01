---
id: T2937
title: Environments: choose the Linux when making one, and list the apps that can be linked
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T02:30Z
parent: T2353
---

## Goal

Settings lets a person make environments. The owner, 2026-12-31 (T2726): "we also let them pick the base image when creating + the folders it has access to", and "only apps that enable host run appear in that list".

The service can already make, rename and remove an environment and change its folders and links later. Missing are two things: a short list of Linux images to pick from, and the installed apps that ask to run commands.

## Done when

- [x] The interface has the list of images and Create takes one of them; without one it uses the default
- [x] The interface lists the installed apps whose package asks to run commands, and no other
- [ ] Each image in the list was tried on x86_64 and arm64: download, a session, installing a tool, files in a project folder owned by the person
- [ ] Settings can call both on an image

## Log

- 2026-12-31T11:17Z started
- 2026-12-31T11:38Z Calls written (Images, Create with image, Apps), Debian, Ubuntu 26.04 and Fedora 45 tried on arm64 with real containers; unit tests and the environments test are waiting for a build slot.
- 2026-12-31T11:58Z The first whole run of the environments test was upset by another trial on the shared build machine (its account file in the same folder); waiting for it to end, then running again.
- 2026-12-31T12:27Z Images, Create with an image and Apps are committed locally; unit tests, new test rows and three real images on arm64 pass. Not yet run on x86_64 or an image.
- 2026-12-31T12:27Z One row of EE40 (an end while a command starts) fails now and then, with and without this change.
- 2026-12-31T12:45Z Whole environments test on arm64: 48 rows pass, EE39 skips (needs an image), one EE40 row (an end while a command starts) failed, as it does now and then without this change.
- 2026-12-31T12:45Z checked: The interface has the list of images and Create takes one of them; without one it uses the default
- 2026-12-31T12:45Z checked: The interface lists the installed apps whose package asks to run commands, and no other
- 2026-12-31T12:46Z Built and read by the coordinator. It goes into image 37. Tried on arm64 with real downloads: Debian 13, Ubuntu 26.04 and Fedora 45. Not yet run on x86_64 or in an image; both come with 37's build.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).

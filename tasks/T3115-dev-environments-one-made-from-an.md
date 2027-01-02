---
id: T3115
title: Dev environments: one made from an earlier image keeps its readable name in Settings
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T21:55Z
parent: T3103
---

## Goal

From image 44 on, new environments start from our own images, and the earlier ones leave the list (os/services/environments/image). Settings takes the readable name from that list. An environment made before then shows “mcr.microsoft.com/devcontainers/base:trixie” where it showed “Debian 13”.

Proposal: the list keeps its two earlier rows, marked as no longer offered, and the service gives them with that mark. Settings then shows “Debian 13” for an environment that has one, and leaves it out where a person chooses an image for a new environment. The names stay in one place, and the next change of images is covered too.

Apps does the part in Settings once the mark has a name. Not urgent, best in the same image as the new list.

## Done when

- [ ] An environment made from an earlier image shows its readable name in Settings on an installed image
- [ ] The earlier images are not offered for a new environment

## Log

- 2027-01-01T21:08Z The service's half is made and its unit tests pass: the list of images keeps the names of the earlier ones in a part of its own, which is never offered (image 44). Settings' half is the apps coordinator's, with desktop 95.
- 2027-01-01T21:08Z OS has done its half for image 44: the service names the images that were offered once in a list of their own, so that no app can offer them by mistake. Settings' half is at work on kit/t3115-past-images, for desktop 95.
- 2027-01-01T21:08Z started
- 2027-01-01T21:11Z Settings' part is on branch kit/t3115-past-images: it reads the list of past images, which is never offered for a new environment. Local types and node tests pass; a hosted Linux run is next.
- 2027-01-01T21:13Z Settings' part is ready for the coordinator at 948b285f2c: hosted Linux run gh-53200241402 passed types, Settings' 163 tests and 50 environment tests of the system package. Not yet seen on an installed image.
- 2027-01-01T21:13Z Settings' half is done, read by the coordinator and given to Kit for desktop 95 (948b285f2c). Settings 163 tests and the system package 50 pass on arm64 Linux (gh-53200241402). A system before image 44 works as before.
  - Left: compare with the service's own description once OS has pushed it, and see it on an installed image that has both.
- 2027-01-01T21:55Z Image 44 is in its full run with the system’s part (53205056831). Its list of earlier images has the same form as our reader takes: a name and the image, in “past”. Left: desktop 95 with our part, then a look at an environment of an earlier image on an installed system.

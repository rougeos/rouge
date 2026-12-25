---
id: T568
title: Versions: what os-release says, now that 0.1 is not the version
status: done
owner: t568-version
area: os
created: 2026-12-22
updated: 2026-12-25T22:52Z
---

## Goal

An installed machine says 'Rouge 0.1' in its os-release file (PRETTY_NAME and VERSION_ID, from image-version in os/include/oci-image.yml), and bootc's version field reads 0.1.

Since D194 a build's version is 1.<date>.<N>, computed from the commit and carried in the image's labels and tags. The text inside the image must not carry that number (two builds of one commit must stay the same bytes, and the number is already the same for one commit, so it may), but it must not say 0.1 either.

Decide what the file says, and make every place that shows a version to a person read the same source.

## Done when

- [x] os-release in every image names the product without the stale 0.1, and its version fields are either the commit's version (D194) or absent, with the reason written in the versions doc
- [x] bootc status, the updater's own output and the boot menu show the same version for one image, and the image's release file names none
- [x] Two sealings of one image with one version give the same boot image, and the version changes nothing in the image's own digest

## Log

- 2026-12-25T21:24Z started
- 2026-12-25T21:24Z Direction from the OS coordinator, read on the test PC and in the sources: the release file, the console's banner, hostnamectl and the boot menu all say 0.1, while bootc and the updater show 1.<date>.<N>.
  - The files in the image name no version. A version there would make every commit a new image even where nothing else changed, and the updater could no longer tell a later version with the same files.
  - The signed boot image names the real one. The sealing step knows it, and the boot image is not part of what the image's digest covers. bootc takes a boot entry's title and file name from there, so the boot menu shows the same version as bootc and the updater.
  - A crash record names the version that ran, where it names 0.1 today.
  - A base run before the merge, then it lands on its own.
- 2026-12-25T21:26Z Read the code. Plan: no version in os-release; seal-image adds VERSION_ID to the boot image's .osrel; trial in an own VM next.
- 2026-12-25T21:57Z Trial in own arm64 VM (main's image): old boot entry 0.1, the new check is red on it; new one green before and after an update and going back. Crash record takes the version from /run/systemd/stub/os-release. Entry names with dots are counted and blessed by the loader.
- 2026-12-25T22:12Z Pushed to base/version-text; full base run 51855531700 started. Same composefs digest for two versions and for none, sealed from one image.
- 2026-12-25T22:51Z checked: os-release in every image names the product without the stale 0.1, and its version fields are either the commit's version (D194) or absent, with the reason written in the versions doc
- 2026-12-25T22:51Z Full run 51855531700 on base/version-text green (39.6 min); R1 ran the new check before and after the update, one and the same. Not run: the repro workflow. Ready for the coordinator.
- 2026-12-25T22:52Z reworded item 2 of 'Done when'; it was: bootc status, the updater's own output and the dev image's release file show the same version for one image
- 2026-12-25T22:52Z reworded item 3 of 'Done when'; it was: The identical-build check still passes with the change
- 2026-12-25T22:52Z checked: bootc status, the updater's own output and the boot menu show the same version for one image, and the image's release file names none
- 2026-12-25T22:52Z checked: Two sealings of one image with one version give the same boot image, and the version changes nothing in the image's own digest
- 2026-12-25T22:52Z The coordinator reworded two items to what was decided at the start: the release file names no version, so it cannot show the same one; and the check of identical builds compares the pieces before sealing, which this does not touch. What was tried is the sealing itself.
- 2026-12-25T22:52Z done

## Result

On main since 2026-12-25. The boot menu, bootc and the updater name one version for one image, before and after an update and after going back. A crash record names it too.

The files of the image name no version: a version there would make every commit a new image. The console and the system's name now say Rouge and the variant, without the old 0.1.

Full run 51855531700: 260 tests pass, 6 are recorded, none failed.

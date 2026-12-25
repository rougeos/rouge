---
id: T568
title: Versions: what os-release says, now that 0.1 is not the version
status: in-progress
owner: t568-version
area: os
created: 2026-12-22
updated: 2026-12-25T21:26Z
---

## Goal

An installed machine says 'Rouge 0.1' in its os-release file (PRETTY_NAME and VERSION_ID, from image-version in os/include/oci-image.yml), and bootc's version field reads 0.1.

Since D194 a build's version is 1.<date>.<N>, computed from the commit and carried in the image's labels and tags. The text inside the image must not carry that number (two builds of one commit must stay the same bytes, and the number is already the same for one commit, so it may), but it must not say 0.1 either.

Decide what the file says, and make every place that shows a version to a person read the same source.

## Done when

- [ ] os-release in every image names the product without the stale 0.1, and its version fields are either the commit's version (D194) or absent, with the reason written in the versions doc
- [ ] bootc status, the updater's own output and the dev image's release file show the same version for one image
- [ ] The identical-build check still passes with the change

## Log

- 2026-12-25T21:24Z started
- 2026-12-25T21:24Z Direction from the OS coordinator, read on the test PC and in the sources: the release file, the console's banner, hostnamectl and the boot menu all say 0.1, while bootc and the updater show 1.<date>.<N>.
  - The files in the image name no version. A version there would make every commit a new image even where nothing else changed, and the updater could no longer tell a later version with the same files.
  - The signed boot image names the real one. The sealing step knows it, and the boot image is not part of what the image's digest covers. bootc takes a boot entry's title and file name from there, so the boot menu shows the same version as bootc and the updater.
  - A crash record names the version that ran, where it names 0.1 today.
  - A base run before the merge, then it lands on its own.
- 2026-12-25T21:26Z Read the code. Plan: no version in os-release; seal-image adds VERSION_ID to the boot image's .osrel; trial in an own VM next.

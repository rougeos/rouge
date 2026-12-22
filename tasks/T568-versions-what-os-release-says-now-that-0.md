---
id: T568
title: Versions: what os-release says, now that 0.1 is not the version
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T19:05Z
---

## Goal

An installed machine says 'Rouge 0.1' in its os-release file (PRETTY_NAME and VERSION_ID, from image-version in os/include/oci-image.yml), and bootc's version field reads 0.1.

Since D194 a build's version is 1.<date>.<N>, computed from the commit and carried in the image's labels and tags. The text inside the image must not carry that number (two builds of one commit must stay the same bytes, and the number is already the same for one commit, so it may), but it must not say 0.1 either.

Decide what the file says, and make every place that shows a version to a person read the same source.

## Done when

- [ ] os-release in every image names the product without the stale 0.1, and its version fields are either the commit's version (D194) or absent, with the reason written in the versions doc
- [ ] bootc status, the updater's own output and the dev image's release file show the same version for one image
- [ ] The identical-build check still passes with the change

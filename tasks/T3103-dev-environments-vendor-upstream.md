---
id: T3103
title: Dev environments: vendor upstream Dockerfiles and publish our own images on GHCR
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T03:28Z
parent: T2937
---

## Goal

Copy the upstream Dockerfiles for our three dev-environment base images (Debian 13 from devcontainers/images, Ubuntu 26.04 LTS from devcontainers/images, and Fedora 45 from fedora-toolbox) into the repo with clear upstream notes so we can pull upstream changes later, build multi-arch (x86_64 and arm64) images in GitHub Actions, and publish them on GHCR under ghcr.io/rougeos/ so we can tune them directly for Rouge.

The owner, 2027-01-01: "Ok. Let's copy the dockerfiles for these images (with a note about the upstream, so we can pull changes) and publish them on github so that we can tune them."

## Done when

- [x] Upstream Dockerfiles (and any helper scripts/configs they depend on) for Debian 13, Ubuntu 26.04 LTS, and Fedora 45 are copied into the repo with upstream source URL, path, pinned upstream commit/tag, license/NOTICE compliance, and sync notes
- [x] A GitHub Actions workflow builds multi-arch (x86_64 + arm64) images and publishes them publicly to GHCR under ghcr.io/rougeos/
- [x] os/services/environments/image and specs/43-dev-environments.md point to our published GHCR images
- [x] All three published images are verified on both x86_64 and arm64 (pull, shell session, installing a tool, project-folder file ownership, Stop/Start persistence)

## Log

- 2027-01-01T19:33Z assigned: agent-env-images
- 2027-01-01T19:34Z Naming (owner, 2027-01-01): "Let's give them consistent names. Like rouge-toolbox-ubuntu." Use ghcr.io/rougeos/rouge-toolbox-debian, ghcr.io/rougeos/rouge-toolbox-ubuntu, and ghcr.io/rougeos/rouge-toolbox-fedora.
- 2027-01-01T19:35Z started
- 2027-01-01T19:35Z Read the sources: Debian and Ubuntu are a Dockerfile plus two devcontainers features; Fedora 45 toolbox is built with KIWI, not from a Containerfile. Names: rouge-toolbox-debian, -ubuntu, -fedora.
- 2027-01-01T19:43Z Definitions, test script and workflow written on base/env-images; arm64 builds wait for a build slot.
- 2027-01-01T20:23Z Waiting for the one build slot: other jobs hold it and stand before us. One earlier turn was lost to an error in our own trial script, now repaired.
- 2027-01-01T20:51Z On base/env-images: definitions, workflow and test; all three built and passed the test on arm64, x86_64 not yet run. Packages are those of the published images (Fedora has one more). The change of the service's list is the last commit, to land only once the images are public. Waiting for the coordinator to read and push.
- 2027-01-01T20:56Z The three images are built and tried on both processors by their own workflow (run 53198139532), read by the coordinator, and go to main now. Debian 306 MB, Ubuntu 273 MB, Fedora 367 MB to download on arm64, against 391, 339 and 367 MB before.
  - Next: they are published from main, the owner makes the three packages public once, and then new environments start from them.
  - Left out against the originals: Oh My Zsh, which would be fetched unpinned at each build. git is the distribution's own, which gets its security updates, and not the newest from source.
- 2027-01-01T21:05Z Published (run 53198665404) and read without an account on both processors: rouge-toolbox-debian:13, -ubuntu:26.04 and -fedora:45, each with a dated tag too. The packages were public from the start, so nobody has to do anything by hand.
  - The list from which a new environment is made names them from image 44 on. An environment that exists keeps the image it was made from.
- 2027-01-01T22:45Z assigned: os-coordinator
- 2027-01-01T22:45Z The building agent has finished its part; the coordinator holds the task until image 44 lands. The list of our own images and their older names is in image 44, in its full run now.
- 2027-01-02T03:28Z checked: Upstream Dockerfiles (and any helper scripts/configs they depend on) for Debian 13, Ubuntu 26.04 LTS, and Fedora 45 are copied into the repo with upstream source URL, path, pinned upstream commit/tag, license/NOTICE compliance, and sync notes
- 2027-01-02T03:28Z checked: A GitHub Actions workflow builds multi-arch (x86_64 + arm64) images and publishes them publicly to GHCR under ghcr.io/rougeos/
- 2027-01-02T03:28Z checked: os/services/environments/image and specs/43-dev-environments.md point to our published GHCR images
- 2027-01-02T03:28Z checked: All three published images are verified on both x86_64 and arm64 (pull, shell session, installing a tool, project-folder file ownership, Stop/Start persistence)
- 2027-01-02T03:28Z done

## Result

On main with image 45. New dev environments start from our own images of Debian 13, Ubuntu 26.04 and Fedora 45, built by our workflow for both processors and published for everyone.
- Each was pulled, opened and used on both processors by that workflow.
- Environments made from the earlier images keep working and keep their name in the list.

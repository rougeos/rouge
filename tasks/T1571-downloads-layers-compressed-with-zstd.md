---
id: T1571
title: Downloads: layers compressed with zstd instead of gzip
status: done
owner: t1571-zstd
area: os
created: 2026-12-26
updated: 2026-12-27T13:09Z
parent: T322
---

## Goal

An update downloads its layers compressed with gzip. With zstd at level 9 the same layers are 17 % smaller: 1,343 MB instead of 1,617 MB for a whole x86_64 image, measured in T322. Pushing takes about as long as today, and unpacking is no slower.

Computers that hold the image already download nothing again when only the compression changes: seen with twelve layers in a test, and read in bootc's code.

It waits for the joint branch, since the updater's guess of the room it needs changes with it.

## Done when

- [x] The published images' layers are zstd, on both architectures
- [x] The updater asks for enough free room: its factor goes by the unpacked size, with a test
- [x] A computer with a gzip image updates to a zstd one and fetches only the layers that changed: seen in the update tests
- [x] GHCR and the runner's own tools take them, and a container can be built on the published image with Podman and Docker

## Log

- 2026-12-27T00:32Z assigned: t1571-zstd
- 2026-12-27T00:32Z The joint branch and the signature rule are on `main`; it can start. With it goes T1783, which touches the same files.
- 2026-12-27T00:36Z started
- 2026-12-27T00:36Z Found the pushes. The lab job's copy to rouge-lab (lab.yml) is where the x86_64 layers are compressed; rouge-dev x86_64 is that image copied with its digest kept. The aarch64 image is compressed by dev-publish push from local storage (dev.yml).
  - The signature and every later job take the digest from those pushes, so zstd at the two compressing places is enough.
- 2026-12-27T00:39Z Built on base/zstd-layers, committed, not pushed. rouge-lab and rouge-dev are compressed with zstd level 9; the publishing steps read the manifest back and fail on a layer that is not zstd. The updater now asks for 8/3 of the layers (the image unpacked over its zstd layers, x86_64: 3,564 / 1,343).
  - The update tests' sequence A, ours (gzip), kernel now takes kernel as zstd and checks that only layers with other content are fetched. Local self-tests pass. Nothing has run in GitHub Actions yet: it waits for base/joint-8 to be on main.
- 2026-12-27T00:40Z Read whole and accepted (local, not pushed). It goes in after the eighth joint branch.
  - The updater still insists on the compressed size only. That is enough: the disk keeps 4 GiB free for the system, and a whole new version writes 3.6 GB.
- 2026-12-27T01:56Z Added: the job that moves the old lab name is taken out here, with its lines in the pages. The test PC follows the public development image since 2026-12-27; the tool that moves a name stays, for the public one.
- 2026-12-27T02:20Z blocked: the eighth joint branch on main: the branch is read and accepted, and pushes after it
- 2026-12-27T03:41Z Merged base/joint-9 into base/zstd-layers and removed base.yml's job lab tag, on the coordinator's word: nothing reads rouge-lab:lab since the test PC follows rouge-dev:latest. rouge-lab now gets commit tags only. Local checks pass; not pushed.
- 2026-12-27T03:42Z Read and accepted (ea2f3d60f, local): the job that moved the lab's own tag goes, since the test PC follows the public signed image. The red check in the installer branch's lint was this branch's: it asked an older tool on the runner something that one cannot be asked. Repaired (c46ebe02c).
- 2026-12-27T05:17Z blocked: In the ninth joint branch; its full run 52061671260 is under way. Then it is merged.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z checked: The updater asks for enough free room: its factor goes by the unpacked size, with a test
- 2026-12-27T08:56Z checked: A computer with a gzip image updates to a zstd one and fetches only the layers that changed: seen in the update tests
- 2026-12-27T08:56Z blocked: On main. Left: main's own run publishes the first zstd image; then the two published images are read back, and a container is built on one with Podman and Docker.
- 2026-12-27T12:07Z The first image with zstd layers could not be signed on main (run 52099913886, both tries): skopeo adds a note about zstd to the entries of an index it copies, and refuses where it must keep the digests.
  - Our index now has that note itself (os/tools/dev-publish), and the self-test copies an index of ours with skopeo, so every branch's lint finds this.
- 2026-12-27T13:09Z checked: The published images' layers are zstd, on both architectures
- 2026-12-27T13:09Z checked: GHCR and the runner's own tools take them, and a container can be built on the published image with Podman and Docker
- 2026-12-27T13:09Z done

## Result

The published images' layers are zstd on both architectures (version 1.20261227.6703, read back from the registry). An update of the test PC fetched 103 MB.
A container built on the published image runs, with Podman 4.9 and with Docker 28, on x86_64 and on aarch64: 25 to 46 s with the download.

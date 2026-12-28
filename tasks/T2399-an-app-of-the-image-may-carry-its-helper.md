---
id: T2399
title: An app of the image may carry its helper
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T14:20Z
parent: T2397
---

## Goal

Software is to be an app of the image, and it has a compiled helper that reads the catalog. `kit-react service-files`, which the base system runs for each app of the image, refuses any app with a helper.

To do: it takes the program with `--helper FILE`, as `kit-react package` does, checks it, and leaves the installing to the base system's element.

## Done when

- [ ] kit-react service-files takes an app with a helper when it is given the program, and refuses it without
- [ ] kit/docs/app-helper.md says where the base system puts the program and its licenses

## Log

- 2026-12-28T14:20Z done

## Result

Not needed, and nothing landed. Software shows texts and pictures of strangers, so it runs in its sandbox and comes as a package (the OS coordinator, T2397). service-files goes on refusing a helper.

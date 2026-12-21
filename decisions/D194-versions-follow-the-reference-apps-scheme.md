---
id: D194
title: Versions follow the reference app's scheme: 1.<UTC date>.<run number>
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D189]
specs:
  - specs/25-hardware-lab.md
---

# D194: Versions follow the reference app's scheme

A published build of Rouge is numbered `1.<UTC date as YYYYMMDD>.<N>`, for example `1.20261221.482`: the scheme of another project of the owner's, called here the reference app.

**Status:** decided on 2026-12-21 by the owner. How the scheme is applied to our images is the base system's coordinator's, marked as such below, and not yet built (task T324).

## The decision, in the owner's words

> "Also, let's re-use the [reference app's] versioning scheme."

The owner's sentence names the app. It is another project of the owner's and is not named in this repository.

## Context

Until now nothing published by this project had a version. An image is known by its commit and its digest; the image's own files say "0.1"; the moving name `latest` of the TEST/dev image ([D189](D189-the-dev-image-is-published-as-rouge-dev.md)) and the lab's tag say which build is the newest that passed. Task T214 had "how a release will be named" as an open item, and the rollback rules ([D185](D185-after-going-back-the-version-left-is-set-aside.md)) speak of "the version left" and "a later version", which needs versions that can be told apart and put in order.

## The scheme

As described to the base system's coordinator by the desktop's coordinator, who read it in the reference app at the owner's word:

- **Format:** `1.<YYYYMMDD>.<N>`. Three numeric parts, so tools that expect a version of three numbers accept it.
- **First part:** the constant 1. Nothing moves it.
- **Second part:** the UTC date of the release build.
- **Third part:** the run number of the release workflow. One workflow serves every channel, so the number is a single rising sequence across channels and two channels can never claim the same version. It is not reset each day.
- **Order:** by date, then by N, both as integers. Anything that does not match the format is refused as not a version.
- **Channels and tags:** the stable channel's tag is `<name>-v<version>`; another channel's is `<name>-<channel>-v<version>`. A release's title for people shows the same version as `YYYY-MM-DD.<N>`.
- **The process around it:** once a commit reaches a channel's branch, nothing is approved or handled by hand at release time; artifacts are published first, versioned and never changed afterwards, and the "latest" pointers move last; while a release of an unstable channel is running, newer commits are gathered into one pending release from the newest commit.

## Options considered

None was put to the owner: the owner named the scheme. Before that the coordinator had none written down.

## Why

The owner gave the instruction and no reason with it; none is added here.

## How it is applied here (the coordinator's, not yet built)

- **N is the run number of the build workflow** (`base`), the one workflow that publishes. Every channel that is ever published, the TEST/dev image today and a product channel later, is published by that workflow, so that the sequence stays single. A run that is started again keeps its number, and so its version: it is the same commit.
- **The date is the UTC date at which that run started.**
- **The version is carried outside the image's files:** as the image's version label, which the updater shows as the version of what runs and what is staged, as a tag in the registry beside the tag per commit, and in the Release's title and notes. It is not written into the files of the image. The reason is the project's goal of images that are identical bit for bit when built twice from the same commit: a date and a run number inside the files would make every build differ, and would change the digest that the signed kernel image checks the system against.
- **The channel is in the image's name** (`rouge-dev` is the TEST/dev channel), so a registry tag is the bare version; a git tag for a channel's release follows the scheme's form.
- **One pending run of `main`, from its newest commit,** is what the scheme's process describes for an unstable channel; it is also what the coordinator proposed to the owner the same day to end runs of `main` that overlap (see T319).

## What it costs

- A version says when a build was made and in which order, not what is in it: two versions do not tell a reader which is "bigger" in features, and there is no part that marks a breaking change.
- The version is not inside the image's files, so a program that wants it asks the updater or reads the label, and a copy of the files alone does not say its version.
- Every publishing path must stay in one workflow, or the single sequence is lost.

## Links

- Publishing the TEST/dev image: [D189](D189-the-dev-image-is-published-as-rouge-dev.md)
- The rollback rules that need an order between versions: [D185](D185-after-going-back-the-version-left-is-set-aside.md)
- The tags a machine follows: [specs/25-hardware-lab.md](../specs/25-hardware-lab.md), section 6

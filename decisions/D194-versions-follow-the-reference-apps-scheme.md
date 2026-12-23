---
id: D194
title: Versions follow the reference app's scheme, 1.<UTC date>.<N>, with the date and N taken from the commit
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

A published build of Rouge is numbered `1.<UTC date as YYYYMMDD>.<N>`, for example `1.20261221.2124`: the scheme of another project of the owner's, called here the reference app. Here the date and N are taken from the commit that was built, not from the build's run.

**Status:** decided on 2026-12-21 by the owner, in two answers the same day: the scheme, then what its last two parts are taken from (task T325). The rest of how it is applied to our images is the base system's coordinator's, marked as such below, and not yet built.

## The decision, in the owner's words

> "Also, let's re-use the [reference app's] versioning scheme."

The owner's sentence names the app. It is another project of the owner's and is not named in this repository.

## Context

Until now nothing published by this project had a version. An image is known by its commit and its digest; the image's own files say "0.1"; the moving name `latest` of the TEST/dev image ([D189](D189-the-dev-image-is-published-as-rouge-dev.md)) and the lab's tag say which build is the newest that passed. Task T214 had "how a release will be named" as an open item, and the rollback rules ([D185](D185-after-going-back-the-version-left-is-set-aside.md)) speak of "the version left" and "a later version", which needs versions that can be told apart and put in order.

## The scheme

As the reference app has it. Rouge keeps its form and its ordering rule, and takes the second and third parts from the commit instead (the section after the options).

As described to the base system's coordinator by the desktop's coordinator, who read it in the reference app at the owner's word:

- **Format:** `1.<YYYYMMDD>.<N>`. Three numeric parts, so tools that expect a version of three numbers accept it.
- **First part:** the constant 1. Nothing moves it.
- **Second part:** the UTC date of the release build.
- **Third part:** the run number of the release workflow. One workflow serves every channel, so the number is a single rising sequence across channels and two channels can never claim the same version. It is not reset each day.
- **Order:** by date, then by N, both as integers. A text that does not match the format is not a version: where it is only read (a status, a list of tags) it is shown as unversioned and ordered lowest; it is refused only where a rule needs an order, such as choosing what an update may move to (corrected 2026-12-22 at the merge of T325: the first wording refused it everywhere, which would have hidden every image built before versions existed).
- **Channels and tags:** the stable channel's tag is `<name>-v<version>`; another channel's is `<name>-<channel>-v<version>`. A release's title for people shows the same version as `YYYY-MM-DD.<N>`.
- **The process around it:** once a commit reaches a channel's branch, nothing is approved or handled by hand at release time; artifacts are published first, versioned and never changed afterwards, and the "latest" pointers move last; while a release of an unstable channel is running, newer commits are gathered into one pending release from the newest commit.

## Options considered

None was put to the owner: the owner named the scheme. Before that the coordinator had none written down.

## Why

The owner gave the instruction and no reason with it; none is added here.

## What the date and N are taken from (the owner, answering T325)

The reference app takes the date from the day of the release build and N from the run number of its release workflow. The base system's coordinator first recorded the same for Rouge (N as the run number of the build workflow), then put the choice to the owner, after the desktop's coordinator relayed two remarks of the owner's: that the image's and the framework's versions need not be aligned, "unless we want them to be aligned? In which case we should use the commit or something", and that "the number just makes it easy to have a monotonically increasing number" (relayed; not read by the base system's coordinator itself).

The two ways put on the board:

- **From the commit.** The date is the commit's, N counts the commits of `main` up to it. Any workflow computes the same version for the same commit, so the image and the framework agree when built from one commit, with nothing to coordinate; two builds of one commit have the same version. It differs from the reference app in what N counts, and a commit published on two channels has one number on both.
- **From the build run, as the reference app.** One rising sequence across channels, exactly the scheme named; a rebuild of the same commit gets a new version, and the version can then never be inside the image's files.

The owner chose the first:

> "From the commit"

## How it is applied here (the coordinator's, not yet built)

- **The date is the commit's own**, its committer date in UTC.
- **N is the number of commits reachable from the commit** (`git rev-list --count`), which for a commit of `main` is every commit `main` holds up to it, merged branches' commits included. This is the coordinator's choice between two counts: the count along `main`'s own line only (first parents) is smaller and easier to read, but it stops rising if a merge is ever made the wrong way round, and two coordinators commit to `main`; the count of everything reachable rises with every new head by construction, which is the one thing the owner asked of the number. On the day of the decision `main`'s head was `1.20261221.2124` by this count (1664 along its own line).
- **Versions are ordered by N alone in practice**, since N rises with every head; the date is there for the reader. The scheme's rule (date, then N, as integers; a text of another form is not a version) gives the same order.
- **The version is carried by the image's version label**, which the updater shows as the version of what runs and what is staged, by a tag in the registry beside the tag per commit, and by the Release's title and notes. It is not written into the files of the image for now. A commit-derived version would not break identical builds if it were (two builds of one commit agree on it); the reason left is cost: a file that changes with every commit, low in the build's dependency graph, would rebuild what depends on it at every commit. Whether and where it goes into the files is decided when it is built.
- **A commit that changes nothing in the image still raises N**, so published versions have gaps. That is accepted: the number orders builds, it does not count them.
- **The channel is in the image's name** (`rouge-dev` is the TEST/dev channel), so a registry tag is the bare version; a git tag for a channel's release follows the scheme's form.
- **The framework, where it is released by itself, computes its version the same way** from the commit it is built from; the image carries the framework at a pinned commit, usually an older one, so the image's metadata names both.
- **A workflow needs the repository's whole history to count** (a full-depth checkout, without file contents), not the single commit it usually fetches.

## What it costs

- A version says which commit was built and in which order, not what is in it: two versions do not tell a reader which is "bigger" in features, and there is no part that marks a breaking change.
- It is not the reference app's scheme to the letter: the form is the same, and what the last two parts count differs.
- The version is not inside the image's files for now, so a program that wants it asks the updater or reads the label, and a copy of the files alone does not say its version.
- `main`'s history must never be rewritten: a force-push could make N fall. It never is.

## Links

- Publishing the TEST/dev image: [D189](D189-the-dev-image-is-published-as-rouge-dev.md)
- The rollback rules that need an order between versions: [D185](D185-after-going-back-the-version-left-is-set-aside.md)
- The tags a machine follows: [specs/25-hardware-lab.md](../specs/25-hardware-lab.md), section 6

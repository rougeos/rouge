---
id: D417
title: Some versions may not be skipped, and the update command takes them by itself
status: decided
date: 2026-12-26
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: [D194]
specs:
  - specs/08-base-build.md
  - specs/21-boot-integrity.md
---

# D417: Some versions may not be skipped, and the update command takes them by itself

A published version can name earlier versions that every computer must have run before it. A computer that is older installs the one in between first, and after the restart the rest follows by itself. To the person it is one update that takes two restarts.

**Status:** decided on 2026-12-26 by the coordinator of the base system. The list is empty today.

## Context

A computer can stay off for a year and then update. It jumps straight from its old version to the newest.

Some changes cannot be made in one jump. The first case is how a person's files are stored ([D415](D415-the-trash-beside-the-files.md)): the version that converts them must follow one that can already read the new form, because a computer can go back one version. The same holds for a new signing key ([21](../specs/21-boot-integrity.md), section 6.5), and for a Mac whose start-up files and kernel change together.

Without a rule, each such change would have to work from every older version, for ever.

## Options

1. **The published version carries the list, and the update command follows it** (chosen).
2. **A list on our server.** It would be a second thing to publish, to sign and to keep in step with the versions.
3. **Each version names only the one before it that matters,** and the computer walks back from one to the next. The same result with one more question to the server for each step, and a gap in the chain is found only half-way.
4. **Never make such a change.** The converting code then has to handle every old version, and going back would lose data.

## Why this one

The list is part of the version, so it cannot disagree with it. One look at the newest version tells a computer everything it has to do. The list only grows, and each jump goes to a later version, so the way always ends.

## How it behaves

- When the version in between cannot be had, nothing is installed, and one sentence says which one is missing. The newest is never taken instead.
- The rest is installed only after the version in between has started well ([D416](D416-a-version-that-does-not-start-is-left.md)). Nothing restarts by itself.
- [D185](D185-after-going-back-the-version-left-is-set-aside.md) is unchanged. If a person went back from the version in between, or it did not start, the newest is not installed over it.

## Consequences accepted

- A listed version is kept on our server for ever, for both processor families.
- A listed version that turns out bad cannot be dropped, only replaced by another that does the same job and starts. For now that other one has to be a version published before the bad one was listed. A new build made afterwards lists the bad one itself, and the update command would ask for it first. The list is empty, so this costs nothing yet.
- Computers that run a version from before this rule do not know the list and would skip. So nothing may be listed until no such computer is supported.
- There is one list for all kinds of computers. A computer takes a version in between even when the change does not concern it.

## Links

- The mechanism: [specs/08-base-build.md](../specs/08-base-build.md), section 10. The rules for whoever publishes: [os/docs/ci.md](../os/docs/ci.md), "Versions that may not be skipped".
- Board task T1489.

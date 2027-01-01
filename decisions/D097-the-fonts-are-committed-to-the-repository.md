---
id: D97
title: The framework's font files are committed to the repository
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D232, D492]
specs:
  - specs/13-app-framework.md
---

# D97: The framework's font files are committed to the repository

The three font files the app framework draws its text with (Inter, its italic, and Fira Code) are tracked files under `kit/fonts/files/`, with their license texts beside them. Nothing downloads them: not a build, not a test job, not a developer's set-up.

**Status:** decided on 2026-12-18 by the owner. Being built the same day under task T202.

## Context

The design language's first choices are Inter for the interface and Fira Code for code (D62). Until this decision the font files were not in the repository: a script, `kit/fonts/fetch.sh`, downloaded two release archives (33.7 MB and 2.5 MB) and a license text from their projects' release pages, checked them against pinned hashes, and extracted three files into a gitignored folder. Every Linux test job of the framework's workflow ran it in its set-up: 8 jobs a run on `main`, 24 downloads and about 290 MB a run, to obtain 2.1 MB of fonts.

On 2026-12-18 the hosted runners could not reach the release host for about half an hour. Three runs lost jobs in their set-up, before any check had run, and the same day's first fix (retrying a refused connection) only made the download more patient. The files in question are small: `InterVariable.ttf` 880 KB, `InterVariable-Italic.ttf` 910 KB, `FiraCode-VF.ttf` 286 KB.

## Options considered

- **Download at job time, with retries** (as it was, with the retry fix). A job still depends on a host we do not run, and still fetches 36 MB to use 2 MB.
- **The fonts in the prepared image the test jobs start from.** Fetched once when the image is made. It was being built when this was decided, and worked for the jobs that start from the image; it does not cover a branch that changes the set-up, a developer's machine, the remote build machine or the macOS job, and it makes the download script an input of the image's key.
- **The files committed to the repository** (chosen). Every checkout has them; nothing fetches.

## Why this option

The owner asked, after reading the day's failures: "Can we vendor the fonts in repo to avoid downloading?", and, given the sizes, the license and the comparison above, answered "Yes". The reasons put to the owner were these: the files add 2.1 MB to a history of 87 MB, once, and again only when a font is updated, which is rare; a committed file covers every place the framework runs and not only the workflow's image; and it removes a script, a marker file and a piece of the image's key instead of adding to them. No earlier decision had ruled it out: the only trace was a comment in an ignore file saying the fonts were never committed, with no reason recorded.

## Costs and consequences accepted

- The repository carries binary files under a license that is not the project's own. Inter and Fira Code are under the SIL Open Font License 1.1, which allows them to be bundled and redistributed with other software provided the license text travels with them; the fonts stay under that license and the project's code stays MIT (D122). The license texts are committed next to the files.
- About 2 MB of history for each version of the fonts that is ever committed, for good: history is not rewritten.
- Updating a font is a commit that replaces a file, by hand, and its recorded hash; there is no pinned URL that says where a file came from other than the folder's README.
- The files are the ones the script fetched, byte for byte (same hashes), so no picture changes.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8.
- `kit/fonts/README.md`: each file, its version, its source, its license and its hash.
- [D62](D062-design-language-first-choices.md): the choice of Inter and Fira Code.
- [D122](D122-mit-license.md): the project's license.
- Task T202.

---
id: T2059
title: Cosmos — Study Arc and offer a choice of features
status: done
owner: Apps browser research agent
area: apps
created: 2026-12-27
updated: 2026-12-27T13:10Z
parent: T503
---

## Goal

The owner, 27 December 2026

“Make sure to properly study arc to understand all of its specific features so that I can choose to keep. Easels for example we won't need, but the fact that favorites and tabs interact more closely than in Chrome might be something we want.”

Study the public desktop documentation. Separate the owner’s choices, options to try and questions that need a decision. Cover workflows a person could lose in a switch to Cosmos.

## Done when

- [x] Separate documented desktop behavior from platform limits and retired features. Include links and a comparison with Chrome.
- [x] Explain how Favorites, pinned and temporary tabs, Spaces and profiles interact through worked examples. Give the owner a short list of choices.

## Log

- 2026-12-27T12:53Z started: Reading Arc desktop guides and release notes, including how Favorites, pinned tabs and temporary tabs behave. Checking the closest comparisons against Chrome documentation.
- 2026-12-27T12:55Z Arc ended desktop service on 22 December. I am checking the original feature tours and dated release notes alongside the current migration guide.
  - The original profile tour separates the tabs in a Space from the logins and Favorites shared by Spaces in the same profile. The Windows and Mac notes describe how to return a pin to its saved address.
- 2026-12-27T12:58Z The Mac notes record a change to which tabs were shared across windows. The later version moved a live page between windows, preserving its place.
  - Chrome also offers vertical tabs, saved groups and split views. The comparison focuses on what is saved and what stays open.
- 2026-12-27T13:02Z Worked through a saved project tab, two Spaces sharing a login, and recovering a cleared tab. Also checked imports, links from other apps, media and the difference between a links export and a full transfer.
  - The migration pages disagree on how nested folders move. The inventory leaves that as an explicit limit.
- 2026-12-27T13:02Z checked: Separate documented desktop behavior from platform limits and retired features. Include links and a comparison with Chrome.
- 2026-12-27T13:03Z The desktop inventory, three worked examples and five candidate questions are with the coordinator. The owner’s choices remain open.
  - This is a documentation study. Some older guides are available only as indexed excerpts, and a running desktop copy could not be checked.
- 2026-12-27T13:09Z I checked the saved-home example, the way profiles span Spaces and the Chrome comparison against the documentation. The study in specs/cosmos-comparison.md links 35 sources and separates the trial from open choices.
  - The comparison starts with one Favorite in three designs. It also covers switching accounts, recovery, links from other apps, windows, extensions, media, imports and the features that went away. T2064 collects the owner’s choices.
- 2026-12-27T13:09Z checked: Explain how Favorites, pinned and temporary tabs, Spaces and profiles interact through worked examples. Give the owner a short list of choices.
- 2026-12-27T13:10Z done

## Result

The Arc and Chrome comparison landed in a8bc596ce. It covers three ways to save a tab, how Spaces and profiles differ, and the workflows to consider when moving browsers.

The owner can try one model in T2058 and choose in T2064. This was a study of documentation and historical examples. A live Arc comparison was unavailable.

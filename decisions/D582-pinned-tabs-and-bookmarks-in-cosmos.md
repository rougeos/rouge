---
id: D582
title: In Cosmos a pinned tab is one lasting item, and a bookmark is too when the tabs are on the left
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D581]
specs:
  - specs/17-first-party-apps.md
---

# In Cosmos a pinned tab is one lasting item, and a bookmark is too when the tabs are on the left

The browser has pinned tabs and bookmarks. Pinned tabs are the small cards at the top of the sidebar in the left layout. Bookmarks are the full tree with its folders. By default they work like this:

| Layout | Pinned tabs | Bookmarks |
| --- | --- | --- |
| Tabs on the left | One lasting item | One lasting item |
| Tabs on top | One lasting item | Ordinary bookmark |

**One lasting item** stands for both the saved page and its open tab. Choosing it resumes the page the person went on to. Closing it leaves the item in place, and it opens its saved page the next time. **An ordinary bookmark** opens its saved page and has no tie to a tab.

**Status** — Decided on 1 January 2027 by the owner in T2064.

## Context

The owner wanted saved pages and tabs to work together more closely than in Chrome. The design study called every saved page a Favorite and asked for one behavior for all of them.

## Options considered

The owner tried three examples in a prototype.

1. A shortcut that brings its tab forward while the tab is open, with the tab listed separately. The study leaned to this one.
2. One lasting item that is both the saved page and its tab.
3. An ordinary bookmark, which opens the saved page in a new tab each time.

## Why

The owner chose by layout and by kind: “by default: in left mode, I want bookmarks and pinned tabs to behave as persistent items. Whereas in top mode the pinned tabs behave as persistent items and the bookmarks behave as ordinary bookmarks.” No further reason was given. The owner also replaced the word Favorite: “the pinned tabs are the little cards at the top of left mode” and “Bookmarks are the full bookmark tree.”

## Consequences

The same bookmark behaves differently in the two layouts. Changing the layout while bookmarks are open needs a rule for the tabs they hold, which the next design proposes.

The word Favorite goes from the browser’s design.

The owner said of a setting for this: “We might expose this as a setting”. That is open.

## Relationship to earlier decisions

Refines [D581](D581-two-layouts-for-cosmos.md), which sets the two layouts. It settles the first part of Q543. Whether several sets of tabs may share one profile remains open there.

See [Cosmos](../specs/17-first-party-apps.md#cosmos).

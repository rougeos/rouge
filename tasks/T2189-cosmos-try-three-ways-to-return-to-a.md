---
id: T2189
title: Cosmos — Try three ways to return to a Favorite
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2027-01-01T20:57Z
parent: T2064
preview: canvas kit/t2189-favorites: Apps/Cosmos/Shortcut to a live tab; Apps/Cosmos/One persistent item; Apps/Cosmos/Ordinary bookmark
---

## Goal

Compare the three behaviors in Q543 in the same browser. Start each example with the Journal article already open and another tab selected. Make choosing Journal, closing the page and returning easy to compare.

Use the T2058 window, local stories and sample profiles in a separate design round. Keep the four layout choices and the original preview intact. Leave the choice with the owner in T2064.

## Thread

- 2026-12-27T20:30Z agent, iteration 1: Choose Journal under Favorites in the sidebar of each example. A winter crossing is already open in the background.
  - The shortcut brings its tab forward. One persistent item shows the article inside Journal. The bookmark opens The outer islands in a fresh tab.
  - Try closing the article with × and choosing Journal again. Switch to Top to see how much room the Favorites take.
  - Please put your preference in T2064. Use this thread for anything you want to change in the preview.

## Done when

- [x] Show the live shortcut, one persistent item and an ordinary bookmark as separate focused examples. The difference is visible in the tabs and in where Journal takes the reader.
- [ ] Keep Close distinct from removing a Favorite. Make the saved address and the current page understandable in each example. Review the drawings and the owner’s response before verification.

## Log

- 2026-12-27T20:22Z started
- 2026-12-27T20:22Z I am comparing the three Journal examples in a separate local design branch. Each starts from the same open story and the same selected tab. The original layout preview stays untouched.
- 2026-12-27T20:24Z I set up kit/t2189-favorites from the same c96a871e2 as T2058. Journal starts on A winter crossing while Reading the fog is active. I will compare the saved home and the article in both tab layouts.
- 2026-12-27T20:26Z The comparison entries now start with the same two visits in Journal. Only the live shortcut can reuse another independent tab. The bookmark always opens its saved page in a new tab. Both linked examples offer a Home action without losing Back.
- 2026-12-27T20:27Z The scoped Cosmos type check passes. In the single-item version the Favorite row now takes the place of a live tab in both layouts. Close leaves its saved title, and removing the Favorite leaves the tab open.
- 2026-12-27T20:29Z All seven entries drew in light and dark. I reviewed the three starting views and the static views after choosing Journal, including the persistent item on top, the addresses in the palette, and closing and reopening at The outer islands. These are sample states, with no automated input or behavior checks.
- 2026-12-27T20:29Z checked: Show the live shortcut, one persistent item and an ordinary bookmark as separate focused examples. The difference is visible in the tabs and in where Journal takes the reader.
- 2026-12-27T20:29Z Signed local commit 797f71323 on kit/t2189-favorites is ready for Apps review. Under Apps/Cosmos the new entries are “Shortcut to a live tab”, “One persistent item” and “Ordinary bookmark”. The original preview is unchanged. The choice remains open.
- 2026-12-27T20:30Z preview: canvas kit/t2189-favorites: Apps/Cosmos/Shortcut to a live tab; Apps/Cosmos/One persistent item; Apps/Cosmos/Ordinary bookmark
- 2026-12-27T20:30Z Reviewed the signed design branch at 797f71323 and the light and dark drawings, including the palette, the top strip and the state after Close.
  - The persistent row shows both the saved name and the open article. On top each such row takes space from ordinary tabs.
  - Attached all three entries to this preview. The examples use sample pages. Interaction checks and integration await design review.
- 2026-12-27T20:30Z blocked: Waiting for the owner to compare the three Journal examples and choose in T2064.
- 2026-12-28T02:17Z Both the toolbar star and the custom palette can remove a Favorite or bookmark directly. On integration with Kit T2210, mark the removal action on each control. Adding a Favorite should still work on the first click. Check both profile states, including the same site saved in just one. The comparison is unchanged.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-31T00:26Z blocked: Waiting for the owner's choice in T2064 (3-way Open Preview consolidated onto T2064).
- 2027-01-01T20:57Z unblocked
- 2027-01-01T20:57Z done

## Result

The three examples were compared in T2064, and the owner chose by layout (D582). They go on in the second design of Cosmos, T2058.

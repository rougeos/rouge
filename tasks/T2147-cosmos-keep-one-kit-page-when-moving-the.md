---
id: T2147
title: Cosmos — Keep one Kit page when moving the tabs or changing the address control
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:29Z
parent: T503
---

## Goal

Try the first Kit T2054 WebView component from 9c389265d in a private copy of the T2058 window. Use a recording host and generated pages to see when the page is opened, navigated or closed.

Keep the owner’s four layouts intact. This tries the interface only. No engine, network, design checks or changes to Open Preview.

## Done when

- [x] Follow a link and exercise Back across the four combinations. Record the page identity and calls. Show what happens if the currently reported location is also fed back as the first address.
- [x] Leave a repeatable example against the actual component and list the remaining gaps for opening and switching tabs and profiles. Keep the design choices open.

## Log

- 2026-12-27T17:23Z started
- 2026-12-27T17:24Z The T2058 layouts share one content slot. In the first Kit component, mounting opens the page, unmounting closes it and each changed src navigates. I will compare a fixed first address with passing the reported address back.
- 2026-12-27T17:26Z The private Browser now connects its existing toolbar commands and location controls to the draft WebView. The first replay deferred for memory pressure. I am preparing the recording host and independent tab comparison.
- 2026-12-27T17:27Z The recorder now covers all four entry points, explicit visits from both launchers and a switch between profiles with the same tab number and address. I split the styling substitute from the frame imports after a cycle in the first test setup.
- 2026-12-27T17:27Z The first guarded replay passed. With a stable first address, each of four starts kept one page identity through four layout changes and four Back commands. Echoing the reported address added eight navigate calls per start, one for each link and each Back reply.
  - Submitting a generated visit from the field or palette issued exactly one navigate. Changing launcher while the request was pending preserved the previous reported page.
- 2026-12-27T17:27Z checked: Follow a link and exercise Back across the four combinations. Record the page identity and calls. Show what happens if the currently reported location is also fed back as the first address.
- 2026-12-27T17:28Z A blank tab closed the prior page. Returning to the old tab opened the last address with a fresh host ID. Removing the per-tab key made other tabs navigate the same host, and two profile changes with equal addresses produced no page command.
  - The first component exposes neither a separate page object nor profile selection. The recorder can check commands and lifetime only. Background history and site data still need Kit and a real engine in T503.
- 2026-12-27T17:29Z The final two runs of build/t2147/replay gave identical call traces in 15 sessions. The private notes and comparison patch are beside the replay. The runs used generated replies and real component handlers. No native page, window, network or preview was used.
- 2026-12-27T17:29Z checked: Leave a repeatable example against the actual component and list the remaining gaps for opening and switching tabs and profiles. Keep the design choices open.
- 2026-12-27T17:29Z I read the private patch and replayed the 15 sessions. The final traces matched both repeats. All 16 layout changes kept their page and Back command on one handle for each starting layout.
  - With a fixed initial address there were no extra visits. Reusing the reported URL as src added one visit after every link and one after every Back.
- 2026-12-27T17:29Z done

## Result

Give WebView its initial address once. Each explicit choice in the field or palette issued one visit. The layout controls kept the current page.

The first WebView still closes its page on unmount. Reopening a tab recovered the address alone. The host and replies were simulated. No preview change or choice about Favorites.

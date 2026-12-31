---
id: T2243
title: Cosmos — Keep the selected command when palette results change
status: done
owner: apps-cosmos-command
area: apps
created: 2026-12-27
updated: 2026-12-27T23:27Z
parent: T503
---

## Goal

A person chooses a tab or Favorite in the palette. Another tab receives a new title, moves in the results or closes just before the command runs. A row number can still point to a different action.

Try real generated palette actions from the samples in a private controller experiment. Leave unfinished typing, ranking and selection behavior open for the design review.

## Done when

- [x] Show the smallest example in which the same query and index identify different results. Count the tab, profile, history and Favorite effects from an ordinary press and a deliberately delayed one, including two tabs at the same address.
- [x] Compare resolving the chosen action against current state with replaying an old closure or using the current row number. Check an action that disappears and a still-valid selection through a harmless update. Keep the preview unchanged and record what is simulated.

## Log

- 2026-12-27T23:19Z started
- 2026-12-27T23:20Z The palette filters actions before using the selected row number. I will test two tabs at the same address, a matching title that moves one into the other’s row, a close and a later visit while a Favorite is selected.
- 2026-12-27T23:20Z The sample connects only the foreground page. The trial will inject a background title into generated state and keep foreground visits on the existing recording host. The local check waits for normal memory pressure while I prepare these cases.
- 2026-12-27T23:21Z The local replays are deferred while memory pressure is elevated. Work on the generated cases continues. The wait is shared with T2242.
- 2026-12-27T23:21Z The private runner now compares Enter on the current row, retaining an earlier action and resolving its intended tab or Favorite again. It records opens, visits, tab selection, history entries and Favorite bindings.
- 2026-12-27T23:21Z blocked: Local memory pressure is elevated. The generated comparison is prepared and its execution will wait for normal pressure.
- 2026-12-27T23:23Z The private harness and replay instructions are prepared. I am waiting outside the Apps lock. Memory pressure has stayed elevated for more than three minutes.
- 2026-12-27T23:25Z unblocked: Normal pressure returned. Running the bounded local comparison, including the next input after an action disappears.
- 2026-12-27T23:26Z Across 48 generated cases, the current index targeted a different command in 10 of 16. A retained command restored six closed tabs and reverted two later visits. Neither happened with a fresh lookup of the selected action.
- 2026-12-27T23:26Z checked: Show the smallest example in which the same query and index identify different results. Count the tab, profile, history and Favorite effects from an ordinary press and a deliberately delayed one, including two tabs at the same address.
- 2026-12-27T23:26Z Two runs matched. The current lookup preserved the intended action across harmless title updates, declined four vanished or changed actions and accepted all four fresh follow-up queries. Only generated callbacks ran. Native delivery and selection behavior remain open.
- 2026-12-27T23:26Z checked: Compare resolving the chosen action against current state with replaying an old closure or using the current row number. Check an action that disappears and a still-valid selection through a harmless update. Keep the preview unchanged and record what is simulated.
- 2026-12-27T23:27Z I independently replayed the 48 cases and matched the recorded trace exactly. The same title, address and row could now identify tab 1 instead of tab 2. Checking the original target against current results kept the 12 valid commands. In all four other cases the old callback did nothing and a new search opened Reading the fog once.
  - The trial checked deliberately deferred actions. A new press of Enter after the results moved still needs a visible selection rule and a native input check.
- 2026-12-27T23:27Z done

## Result

The results landed in 57f733ead. I reproduced all 48 cases with generated pages and a recording host. Checking the intended choice against current results kept twelve commands and declined four. All four accepted a fresh search. Native input and visible selection still need review.

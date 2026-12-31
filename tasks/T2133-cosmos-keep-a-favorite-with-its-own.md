---
id: T2133
title: Cosmos — Keep a Favorite with its own profile after the web engine stops
status: done
owner: apps-cosmos-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T16:50Z
parent: T503
---

## Goal

Kit T2054 puts web pages in a separate process. Check the first window against the proposed crash and reload behavior with generated events and two profiles.

Follow a link from a Favorite, switch profiles and change the layout as the engine stops. Keep the choice between a shortcut, a persistent tab and an ordinary bookmark open.

## Done when

- [x] Trace which tab, saved address and committed page survive. Try a late event and a close before a requested reload. No old event should change the other profile.
- [x] Supply a replay and the smallest missing Kit behavior, if any. Separate simulated evidence from checks that need the real engine and mark open choices.

## Log

- 2026-12-27T16:42Z started: Compare the current Kit proposal with the Journal detour. Use a two-profile simulation to isolate explicit Reload, a close and late callbacks after an engine stop.
- 2026-12-27T16:44Z T2058 ties Journal to a tab in Personal and keeps its home when that tab closes. The Kit prototype at 36d4fddf5 stops all pages together and brings each one back on its own Reload.
  - Checking whether an unfinished navigation can affect the retained address and whether the app can identify a late update.
- 2026-12-27T16:44Z The proposed state separates a committed page from a pending address. At 36d4fddf5 the engine remembers one address and Reload uses it. The existing React view has no stopped field.
  - Smallest case for Kit is a commit of B, a request for C, then a stop before C commits. Confirm Reload still opens B. No claim about when the live engine sends an address change.
- 2026-12-27T16:46Z The offline trial now has four stop points around the profile, tab and layout changes. It compares Reload with close before dispatch, same-number tab reuse and close during a pending reload.
  - The run waits for normal memory pressure. Static checks continue.
- 2026-12-27T16:46Z A separate case at 36d4fddf5 affects a shared engine that is still present and silent. Close Journal, then deliver a queued Reload on its retained handle. View::reload stops the shared engine before looking up the removed view.
  - Check the view first to leave Studio alone. This is a source reading for Kit to verify in the existing two-page test.
- 2026-12-27T16:47Z blocked: Static review and offline replay are prepared. Waiting for normal memory pressure to run the small model under the shared Apps lock.
- 2026-12-27T16:48Z I ran the in-memory model across all 64 combinations. Opening Journal after Close used its home. Reload on the surviving tab returned to the article. None of the six deliberately incorrect versions passed. The silent-engine ordering is a projection from source and still needs an engine check.
- 2026-12-27T16:48Z unblocked: The Apps coordinator ran the current model under the Apps lock and confirmed all cases. Reviewing that evidence against the source notes.
- 2026-12-27T16:48Z The Apps coordinator ran the model once independently under the lock. My two runs at normal memory pressure matched. All 64 generated paths passed and all six injected faults were caught.
  - Journal on Personal 3 reloaded A winter crossing. Closing first left The outer islands as its home. The stale responses and queued command did not move a replacement tab or Studio, even with the same tab number.
- 2026-12-27T16:48Z checked: Trace which tab, saved address and committed page survive. Try a late event and a close before a requested reload. No old event should change the other profile.
- 2026-12-27T16:48Z Run python3 -I -B -S build/t2133/run.py on the Apps Mac. The notes and trace beside it separate the offline model from the Kit checks.
  - The silent-engine ordering is a projection from source. Real engine exit, address timing, profile separation, native history and view lifetime still need Kit. Shortcut, persistent tab and bookmark behavior stay open for design review.
- 2026-12-27T16:48Z checked: Supply a replay and the smallest missing Kit behavior, if any. Separate simulated evidence from checks that need the real engine and mark open choices.
- 2026-12-27T16:50Z done

## Result

The browser model kept the current article, the Favorite home and the unsubmitted draft separate in all 64 paths. Six deliberately wrong versions failed. No design choice has changed.

Kit confirmed a late Reload from a closed tab could stop other tabs on a silent engine. T2054 is checking the repair and the address to restore. Real browsing and profile storage still need T503.

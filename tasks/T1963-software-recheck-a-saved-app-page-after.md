---
id: T1963
title: Software — Recheck a saved app page after reopening the store
status: done
owner: Software controller agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:23Z
parent: T508
---

## Goal

Test a page saved before a catalog moved. Reopen Software in a second process and compare the saved selection with the current source, including the case where the app returns with the same name and ID. Use private generated data and the T1869 observations. Keep the installed service check separate.

## Done when

- [x] Exercise the Software controller with a changed source, a missing or unavailable answer and an unchanged second source. Record which pages can offer Install and which requests reach a recording service.
- [x] Check a fresh selection after the catalog returns and a change between reopening and pressing Install. Separate evidence from the replay, installed image observations and work still required.

## Log

- 2026-12-27T05:17Z started: Compare a selection held across processes with each current catalog. Record what would reach Install without installing anything.
- 2026-12-27T05:19Z The controller requires a source mark on a catalog result, but it also accepts a direct lookup without one.
  - The replay will compare an older saved page missing its mark with an intentional lookup. Saving the page is a private stand-in.
- 2026-12-27T05:20Z Two processes reopened the same generated index. A saved result with its source mark rejected a different supplier of the identical catalog. The unchanged second source still offered Install.
  - Passing a saved page with no mark straight through acted like a new lookup. The recorder saw one Install on a simulated press. A guard in the private decoder skipped that page and kept new lookups working.
- 2026-12-27T05:21Z A Watch change and a press in the same turn sent no Install, including a second press of the retained action after List returned.
  - Memory pressure rose before a separate control for a change that the store has not yet heard about. The extra run deferred.
- 2026-12-27T05:22Z At 3d980946f, one save and 21 reopening cases passed after pressure returned to normal. The two processes used the same generated SQLite index. Across independent cases the fake recorded 23 List, 22 Watch, 12 Look, 5 Refresh and 9 Install calls. Nothing was installed.
  - A fresh choice worked after republication. With the change withheld from Watch, the fake received one Install for the same ID, source name and commit while the reviewed and current marks differed. The receiving service’s response is untested.
  - The private JSON caller models restoration. T1869’s image observations cover the sources, not Software reopening. Handed the replay and trace to the coordinator.
- 2026-12-27T05:22Z I reread the controller and repeated the save and 21 reopen cases. My trace matched the first run, with nine simulated Install calls. An incomplete saved page and an intentional direct lookup have the same shape. Reject a missing source mark at the point of restoring a catalog page.
  - With the notification withheld, the fake received the requested build under a changed source. T1773 explains why checking the source after Install is still necessary. No installation took place.
- 2026-12-27T05:22Z checked: Exercise the Software controller with a changed source, a missing or unavailable answer and an unchanged second source. Record which pages can offer Install and which requests reach a recording service.
- 2026-12-27T05:23Z checked: Check a fresh selection after the catalog returns and a change between reopening and pressing Install. Separate evidence from the replay, installed image observations and work still required.
- 2026-12-27T05:23Z done

## Result

A marked catalog selection stayed retired after replacement, even with identical content. The private restoration check rejected incomplete selections and kept direct lookup available. A source change that Software had yet to hear about could still reach the recorder. The installed service and real page restoration remain untested.

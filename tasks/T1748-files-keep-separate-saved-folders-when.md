---
id: T1748
title: Files — Keep separate saved folders when the desktop offers two windows
status: done
owner: Files session agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:11Z
parent: T1709
---

## Goal

T1684 restores the first known placement. Prepare the private session logic for two saved windows using Kit T1509. Keep each placement with its own state from the start. Preserve the shared directory cache, database and transfers.

The New Window design and starting folder stay with T1709. Work on the existing saved rows independently of that choice.

## Done when

- [x] Demonstrate independent state for two known placements in either order. Skip unknown and repeated IDs. An empty offer must not remove saved work or create a visible window.
- [x] Check closing one placement during a read, then using the same placement again. The retired reader cannot replace the new folder. Keep the other window and transfers available. Describe what still requires the desktop.

## Log

- 2026-12-26T18:03Z started
- 2026-12-26T18:05Z Kit asks for all known placements front to back in one update. The current Files launcher keeps only the first. Preparing an isolated restore handler with one live record per placement, each bound to its private row and read lifetime.
  - Normal placement reuse requires the last browser to close. Testing that case separately from a generated later saved row at the same placement while its sibling stays open.
- 2026-12-26T18:07Z The isolated restore handler published both saved folders and sizes together, in both offered orders and both startup modes. A reused placement resolved to the right private key. Empty, unknown and repeated IDs left the other rows intact. A late offer added a saved browser.
  - A controlled delay at directory read let the sibling finish first. Closing the slow row released its subscription without canceling the shared transfer. The older callback could not replace the new folder after either a natural last-close reuse or a generated same-placement row with the sibling open.
- 2026-12-26T18:07Z checked: Demonstrate independent state for two known placements in either order. Skip unknown and repeated IDs. An empty offer must not remove saved work or create a visible window.
- 2026-12-26T18:08Z The first seven cases passed. The next pass adds navigation while a read is pending, an unavailable saved folder and the hidden initial claim. It stopped at the Mac memory pressure check before starting the build. Preparing handoff notes while waiting for normal pressure.
- 2026-12-26T18:09Z All ten private cases passed after pressure returned to normal. The same active row could navigate during a held read without reverting. A missing saved folder stayed unavailable in its own place while its sibling loaded. An empty visible start took only the hidden claim.
  - This proves the model and the real Files cache, controllers, database and transfer queue through Kit’s JavaScript dispatcher. The producer was held and simulated. Actual desktop commit, placement, focus and restart delivery remain separate from this nonvisual trial.
- 2026-12-26T18:09Z checked: Check closing one placement during a read, then using the same placement again. The retired reader cannot replace the new folder. Keep the other window and transfers available. Describe what still requires the desktop.
- 2026-12-26T18:11Z Coordinator replay on 4f3325d13 passed 10 of 10 cases. The initial publication contains both saved browsers before the first read. A delayed listing could not replace a newer visit to the same browser.
  - Reuse beside an open sibling needed a generated row. Ordinary reuse worked after the last close. No desktop window was drawn.
- 2026-12-26T18:11Z done

## Result

The private launcher trial restored two browsers with independent folders, sizes, views and sidebar widths. Both orders and all ten cases passed twice. One browser could close during a delayed read without changing its replacement or stopping the shared queue.

The transfer producer was simulated. T1750 checks requests between browsers. T1709 still needs a real desktop launch and design review.

---
id: T1792
title: Files — Check saved windows against the desktop’s restore list
status: done
owner: Files window agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:19Z
parent: T1678
---

## Goal

T1678 found 47 saved windows. A timeout alone could discard a window the desktop might still offer. Kit T1771 now defines which placements the desktop is holding.

Compare the new contract with the current Files database in a private trial on generated records. Keep manual recovery open in Q540. No real placement may be removed.

## Done when

- [x] Compare known and unknown answers with an accepted but undelivered placement, a window opening or closing during the request and a new session. Distinguish what the desktop has forgotten from what Files still needs.
- [x] Reopen the generated database and check retained rows, sidebar choices, other windows and transfer history. Give a repeatable comparison, the exact public interface tested and any missing support. Do not change recovery policy.

## Log

- 2026-12-26T21:15Z started
- 2026-12-26T21:15Z Checked the committed T1771 branch at 226b7f52e. Protocol v2 get_held names possible future restores. Unknown invalidates any preceding names. The Kit package in that revision does not yet export forgottenWindows.
  - I will isolate the simulated answer, use Files 29a9b5617 and reopen a generated database. A positive desktop answer alone will never authorize disposal.
- 2026-12-26T21:17Z The first replay used 47 generated rows and the current Files window controller. With one active window and one pending, 45 placements were asked about. Four were held by the simulated desktop. A positive answer for the other 41 did not by itself authorize discarding any.
  - Unknown, a partial reply ending in unknown and a missing reply all kept the rows. A previous session’s late answer was ignored. The accepted placement still resolved to its original folder after the database reopened.
- 2026-12-26T21:17Z checked: Compare known and unknown answers with an accepted but undelivered placement, a window opening or closing during the request and a new session. Distinguish what the desktop has forgotten from what Files still needs.
- 2026-12-26T21:17Z The initial comparison expected a null size object for the fresh replacement. Files correctly returned no saved size. After correcting that expectation, the replay passed.
  - One generated window closed explicitly and another used its position with a different key. The old answer did not match the new row. The 46 unrelated windows, the replacement’s collapsed 291-point sidebar and three transfer records survived a reopen.
- 2026-12-26T21:18Z Two final replays agreed. TransferRequests saved pending, claimed and answered examples. All three fresh database connections read the same history as earlier-session evidence, including progress and a saved answer.
  - Run bash build/t1792/replay. The README identifies the public get_held contract and the generated replies. Both local Kit refs still point to 226b7f52e without a committed forgottenWindows export. The actual transport and Files recovery choice in Q540 remain open. No cleanup was applied.
- 2026-12-26T21:18Z checked: Reopen the generated database and check retained rows, sidebar choices, other windows and transfer history. Give a repeatable comparison, the exact public interface tested and any missing support. Do not change recovery policy.
- 2026-12-26T21:18Z My replay on 29a9b5617 matched the final comparison. A known empty desktop reply left all 47 rows in place without a separate release from Files. When a new window reused a closed window’s position, comparing the key and placement together protected its state.
  - The generated database survived three reopens with all three transfer records. Kit has the result. No desktop or real user data was involved.
- 2026-12-26T21:19Z done

## Result

Compared 47 generated records with the desktop’s proposed restore list. An accepted window came back with its original folder. Checking the window key and placement together protected a newly opened window from a late reply. Preferences and transfer history survived all three database reopens.

The desktop and Kit replies were simulated. T1678 still needs the public client and the choice about recovery after a crash. Files keeps existing records.

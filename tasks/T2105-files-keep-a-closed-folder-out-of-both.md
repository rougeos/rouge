---
id: T2105
title: Files — Keep a closed folder out of both recovery paths
status: done
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T15:20Z
parent: T1678
---

## Goal

Two controls in T2100 brought back a closed folder when Files relied on stale ownership or a placement alone. Try the smallest change to the simulated Files dispatcher that keeps an explicitly closed folder closed.

Keep saved data if the evidence is uncertain. An unrelated folder and a new window in the same position must keep working. Use the Kit T2075 candidate with generated data only.

## Done when

- [x] Show both controls fail without the change. Repeat the partial restore, replacement and second launch with the proposed guard. Keep offers for eligible folders.
- [x] Separate protection within one run from what can be established after restart with a failed write. Identify any outstanding evidence needed for integration and leave installed apps and previews alone.

## Log

- 2026-12-27T15:13Z started: Reproducing the two T2100 failures with Kit 9471f90c9. Testing a shared key and placement check for both paths, with a fresh process to distinguish a recorded Close from evidence held only in memory.
- 2026-12-27T15:15Z Replayed all 31 T2100 cases with Kit 9471f90c9. Output matched the previous run byte for byte.
  - With the deletion refused, a late desktop request reopened Plans after Reports was declined. A failed ownership update during partial restore also put closed Plans back in the offer with Reports.
- 2026-12-27T15:16Z The first guarded replay passed 36 generated cases. Both paths required a shown lifetime matching the saved key and placement. Close blocked it in memory and updated its existing membership before trying the separate row deletion.
  - The late Restore opened nothing. A failed owner write followed by a refused deletion offered and opened Reports alone. A new key in the same position still worked. I am checking what remains knowable after a fresh process loses all in-memory evidence.
- 2026-12-27T15:17Z checked: Show both controls fail without the change. Repeat the partial restore, replacement and second launch with the proposed guard. Keep offers for eligible folders.
- 2026-12-27T15:17Z A fresh Node process rechecked 41 generated databases. With a recorded Close, repeated desktop requests opened Reports once. After a failed owner change and a failed deletion, a saved Close alone still let only Reports be offered and opened.
  - When the owner change, marker and deletion all failed before the next press, every saved Files row, trial membership, receipt and Kit record matched the case where both folders were genuinely lost. The restart offered both. In-memory exclusions also disappeared after acknowledging the last report.
- 2026-12-27T15:19Z Two final replays matched byte for byte. Run python3 -B build/t2105/run.py. See build/t2105/notes.md, dispatch.diff and result.log. Each replay covers 31 unchanged and 42 guarded cases. The original controls now repeat the same declined answers, with a separate accepted Reports case.
  - Use one key and placement check for desktop Restore and crash offers, including after a folder read. Persist Close independently of deletion. Missing membership skips that folder and retains the row. Legacy rows need a transition.
  - The three LIMIT lines show the loss of protection on restart without surviving evidence. Kit records and Files SQLite controllers ran against generated inputs. Dispatch, presses, unit identity, fault reports and late desktop delivery were simulated. Installed behavior and a reliable signal across total write refusal remain unverified.
- 2026-12-27T15:19Z checked: Separate protection within one run from what can be established after restart with a failed write. Identify any outstanding evidence needed for integration and leave installed apps and previews alone.
- 2026-12-27T15:20Z Independent replay matched the recorded output for all 31 original and 42 guarded cases. Persisting Close separately kept Plans closed when deletion failed. Reports still reopened after a restart.
  - If every relevant write failed, the surviving rows and Kit record were identical to the genuine two-folder crash. Keep this limit and the legacy window case explicit in T1678.
- 2026-12-27T15:20Z done

## Result

Remembering Close independently of deletion kept a closed folder out of both simulated recovery paths. A replacement window in the same position could still open.

A restart loses that protection if no evidence of Close survives. T1678 retains the migration and installed checks. No production behavior changed.

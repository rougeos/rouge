---
id: T2172
title: Files — Keep the chosen USB file through Open or Replace
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:16Z
parent: T2031
---

## Goal

Use Kit T2137 with the Files dialog for other apps (T659). Try a held folder and selected items at confirmation. A replacement under the same name after selection must not inherit the earlier confirmation.

Use only generated items and a private copy of Files. Check the dialog up to confirmation. The portal grant and a real eject remain separate.

## Done when

- [x] With the actual Files check and Kit call, compare Open and Replace, a changed item, a changed folder, a new name and unavailable holds. Show when the hold was taken and whether the caller still sees the original choice.
- [x] Cancel during a delayed request, change the selection, and close a volume. Show release counts and what the caller sees. Supply a small replay, a proposed integration and any missing Kit support.

## Log

- 2026-12-27T19:05Z started
- 2026-12-27T19:06Z At 4888283ee pinChoice accepts folderHeld and item.held. The existing identity comparison applies if a hold cannot be obtained. A released hold gives folderUnavailable.
  - I am tracing the Files selection so a later lookup cannot silently replace the earlier choice.
- 2026-12-27T19:09Z The draft takes both proofs on the open parent inside the existing Files listing and stamp checks. It keeps each choice through pending pins, including when a new selection supersedes one.
  - The trial supplies one closing signal per generated opening. Home and transfer dialogs keep their original path.
- 2026-12-27T19:11Z Nineteen generated cases passed using Files 4f57e15da and Kit JS 4888283ee with a simulated native host. The unchanged Open and Replace both delivered a same-name replacement in the control. The draft sent the original holds and reported changed. A replaced folder gave folderUnavailable.
  - Sixteen batches released all 20 simulated pins. A new name kept just the folder and refused a later occupant. With neither hold nor stable identity, the documented fallback still accepted the replacement.
- 2026-12-27T19:11Z checked: With the actual Files check and Kit call, compare Open and Replace, a changed item, a changed folder, a new name and unavailable holds. Show when the hold was taken and whether the caller still sees the original choice.
- 2026-12-27T19:15Z The expanded replay passed all 35 generated scenarios at normal pressure. Each of the 35 batches released once and all 58 simulated held slots closed across 34 pin calls.
  - Cancel and volume closing returned canceled. A departed caller saw no reply. A late success from an older selection could only release that batch. A copy in the same Files queue finished after the chooser closed. An independent release during Replace gave folderUnavailable.
  - The private patch applies at 6334766f0. It routes the actual requestDialog closure and Files server through Kit JS 4888283ee, with a stand-in at the native boundary. No installed check, portal grant or real eject.
- 2026-12-27T19:15Z A delayed worker that first held the replacement after a silent change could still confirm it on an unproven disk in the model. A prior identity refused the same replacement. A real change to the generated directory listing required reselection.
  - Kit already carries the original holds through pinChoice. Guaranteeing an earlier display would need a prior live item or a reliable generation to compare at acquisition. Production still needs routing by the verified opening.
- 2026-12-27T19:15Z checked: Cancel during a delayed request, change the selection, and close a volume. Show release counts and what the caller sees. Supply a small replay, a proposed integration and any missing Kit support.
- 2026-12-27T19:16Z I reviewed the proposal and replayed all 35 cases against the Kit candidate. The traces matched exactly. All 35 batches released once, all 58 held slots closed and the separate copy finished. The patch applies to main at 6334766f0.
  - Neither a replacement before the first hold with no lasting identity nor a later portal grant is covered by the confirmation. No installed or physical disk check.
- 2026-12-27T19:16Z done

## Result

Open and Replace detected same-name replacements after the chooser held the original. A released folder stopped confirmation. All simulated holds were released.

The model accepted a swap before the first hold if it had no other proof. It also accepted one without any proof. A live disk and the subsequent grant still need separate checks.

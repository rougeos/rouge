---
id: T2132
title: Files — Keep a selection tied to its disk while a copy waits
status: done
owner: apps-disk-items
area: apps
created: 2026-12-27
updated: 2026-12-27T16:50Z
parent: T2031
---

## Goal

Kit T2037 is on main. Trace how Files should keep an item on a FAT or exFAT disk through selection, a queued copy and a decision about replacing a file.

Use generated items and inactive transfers. Try shutdown while the request waits. Include a name the disk refuses. Keep mount policy and design choices open.

## Done when

- [x] Compare the Files calls with the Kit interface. Identify where to acquire, recheck and release the held items, including during eject and replacement.
- [x] Give a small replay or exact traces for a delayed answer, disk replacement and a refused name. Distinguish actual behavior from the model and name remaining installed checks.

## Log

- 2026-12-27T16:42Z started
- 2026-12-27T16:42Z The copy queue offers Keep Both and Retry. Replace belongs to the Save dialog, whose handoff checks a separate choice. Both paths need to retire the old opening before accepting a delayed answer.
  - The Files plan leaves active writes alone during closing. Kit’s example stops copies. I will keep those paths distinct in the trace.
- 2026-12-27T16:44Z Kit can keep a chosen file and its folder open for one action. Files currently asks for lasting identities after choosing the destination, then copies them as bytes. FAT and exFAT need the original live objects on both sides from the moment of choice.
  - The Save handoff carries an identity or an unknown result. A local check alone cannot guarantee the later handoff still has the item the person confirmed.
- 2026-12-27T16:46Z checked: Compare the Files calls with the Kit interface. Identify where to acquire, recheck and release the held items, including during eject and replacement.
- 2026-12-27T16:46Z Mapped each selection, queue admission, retry, Save confirmation and release point. Kit’s mounted checks include a:b on FAT and exFAT, refused before the first byte. Files needs to carry the disk’s reason separately from a malformed name.
  - The earlier generated dialog check rejected the previous Replace after an explicit choice on another disk with the same label. The new prompt alone could succeed.
- 2026-12-27T16:47Z Kit clarified that a running copy keeps its items until it answers. Closing releases idle items immediately. Releasing under a running operation can make the last check report the wrong file.
  - The earlier forced exit left two claims and one waiting request. Restart refused all three and started nothing. The optional local replay deferred under elevated memory pressure, so the shutdown trace uses the existing results and a source walk.
- 2026-12-27T16:47Z checked: Give a small replay or exact traces for a delayed answer, disk replacement and a refused name. Distinguish actual behavior from the model and name remaining installed checks.
- 2026-12-27T16:48Z Memory pressure returned to normal and the small replay passed. Files refused a held object in its current byte-only queue. Shutdown canceled the waiting copy with no late start. A simulated committed copy remained complete.
  - Kit’s JavaScript released a delayed hold after cancellation. The model rejected an old Replace and a changed file in the new folder. The mock disk refusal kept its reason. Actual media, installed grants and whole-device eject remain to check.
- 2026-12-27T16:50Z done

## Result

Kit can hold a selected item on FAT and exFAT. Files still needs to keep those objects through a queued transfer and its prompts. I verified the inactive queue, the simulated handoff and the corrected guidance for releasing idle items on eject.

T2031 and T659 retain the installed media and Save checks. No real disk was mounted or modified.

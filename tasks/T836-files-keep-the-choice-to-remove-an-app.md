---
id: T836
title: Files — Keep the choice to remove an app specific to one installation
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:07Z
parent: T771
---

## Goal

Turn the T818 trial into the independent Files logic for Move to Trash in Apps. Keep the app alone and the app with its data as distinct choices. Changing the selection or replacing the installation invalidates the original question.

Work with the T817 inventory information and the evidence agreed with OS in T770. Use a controlled recipient until the platform supports removal. Leave the design in T771 and ordinary file Trash separate.

## Done when

- [x] Check both choices, Cancel, an unknown size, no installation record, an update, a reinstall, an image copy and a changed selection. Missing evidence or a lost reply must never authorize another removal.
- [x] Review the Files logic and check it on both Linux targets. Report which facts the platform must still supply before Files can offer real removal.

## Log

- 2026-12-23T13:46Z started: Reading D520 and the T818 trial alongside the current List and installation evidence. Starting the isolated Files branch with generated inputs only.
- 2026-12-23T13:49Z T817 List identifies id, source, active place and whether the image also carries the app. It does not yet supply the installation record or a removal operation. An absent record field cannot stand in for the explicit unrecorded case.
  - The Files logic will accept an already-read selection and independent installation evidence. A controlled recipient will check the captured identity again at delivery.
- 2026-12-23T13:50Z The nonvisual Files controller accepts already-read inventory facts and separate installation evidence. Kit T817 at 79e720394 passed two in-process checks using its own List example. The current example alone authorizes neither choice. With generated evidence, a normal account copy can proceed, an image copy and an account update over it cannot.
  - Files and a typed T817 example compiled with a scratch mapping to the checked-in pictures package because the shared installation lacks that package link. No service or UI involved.
- 2026-12-23T13:52Z Reproduced a delayed List restoring the previous app after selection changed to Mail. Invalidating outstanding List callbacks on each relevant change now leaves Mail selected. Returning to the original row cannot revive an earlier read.
  - All nine Files checks and two Kit example checks now pass. Reads started before the recipient settled could not reopen removal after a lost reply. A new List on the same selection could. The controlled recipient accepted updates and declined same-second replacement. Strict Files and T817 example types passed.
- 2026-12-23T13:52Z checked: Check both choices, Cancel, an unknown size, no installation record, an update, a reinstall, an image copy and a changed selection. Missing evidence or a lost reply must never authorize another removal.
- 2026-12-23T13:52Z Signed and verified local af74f7e0f on kit/t836-files-removal from b258b3cae. Two Files files only, no preview edit or push.
  - T807 and Kit still need to expose a stable installation identifier or explicit unrecorded status, compare at removal and report a replacement or refusal. Two unrecorded installs with the same source between readings are indistinguishable and never allow data deletion. The real selection still needs system, installed and saved-data facts from the shared inventory.
- 2026-12-23T13:52Z blocked: Ready for Apps review and the two Linux checks. Generated Mac checks cover the independent logic only. Real removal remains unavailable until the platform supplies the evidence and operation.
- 2026-12-23T13:56Z blocked: Reviewed af74f7e0f and the failing then passing delayed selection check. The nine Files checks and two Kit examples pass locally. Waiting for the next shared check on both Linux targets. The current platform list cannot enable removal.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T14:18Z OS proposes Remove without data deletion, followed in a later stage by a separate operation for Files and Settings. Asked how it binds the erase to the same confirmed installation. Do not send an unguarded follow-up by app ID.
- 2026-12-23T14:21Z OS confirmed in #6382 that Files and Settings will need the app ID, source and confirmed installation to erase data after removal. A new installation invalidates that choice. If erasing fails, say the app is removed and its data is kept. Keep the destructive action off the live path pending T770.
- 2026-12-23T15:07Z Landed the independent controller in 028faeb6b. Both Linux targets in 51351437019 passed the selection, same-second reinstall, cancelled callback and lost reply cases. The unrelated T625 failure in Kit remains separate.
  - Real removal needs the account source and installation evidence from T807 and an operation that compares the selected installation at delivery in T770. No data deletion is wired to this controller.
- 2026-12-23T15:07Z checked: Review the Files logic and check it on both Linux targets. Report which facts the platform must still supply before Files can offer real removal.
- 2026-12-23T15:07Z unblocked: Both Linux logs and the merged files have been reviewed.
- 2026-12-23T15:07Z done

## Result

The controller in 028faeb6b binds the choice to the selected installation. A changed selection closes the question. A lost reply requires a fresh list. The real operation and its design stay with T770 and T771.

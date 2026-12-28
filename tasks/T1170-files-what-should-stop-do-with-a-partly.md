---
id: T1170
title: Files — What should Stop do with a partly copied folder?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-27T03:14Z
parent: T797
---

## Goal

Each finished file can already be in the destination when someone stops a folder copy. A second app may also have added something there. Decide what Files should offer for the folder that remains.

This covers an explicit Stop. T1163 covers the name while copying. T881 covers what Files remembers after a crash.

## Choice

After Stop, should Files keep the 80 completed files and show “Stopped · 80 of 100 copied” with Show in Files?

No dialog would interrupt you. You could inspect the folder and move it to Trash yourself. An extra Move to Trash button on the stopped transfer would act on the whole folder, even if someone added files.

1. Keep completed files and show Show in Files
2. Also offer Move to Trash on the stopped transfer
3. Ask in a dialog each time

Lean: 1

## Answer

- 2026-12-27T03:12Z option 1: Keep completed files and show Show in Files; Let's keep it the same dialog that transforms, not a new dialog on top.

## Thread

- 2026-12-26T12:13Z agent: Yes, all 80 completed files would stay. I meant an optional action on the stopped transfer, with no dialog when you press Stop. Moving the whole folder to Trash could also take unrelated files someone added.
  - [Finder in Monterey](https://www.macrumors.com/how-to/pause-copying-file-resume-it-later-monterey/) leaves a faded item that you can resume. [Reports about Windows Explorer](https://superuser.com/questions/1131095/canceling-file-copy-operation-in-windows-7) describe completed files staying in place. That Windows example is older. I haven’t verified current Explorer.
  - I recommend keeping the files and offering Show in Files. You can inspect the folder and use the normal Trash command there.
- 2026-12-27T03:13Z agent: The same transfer dialog will change to “Stopped · 80 of 100 copied” and offer Show in Files. The originals and the completed copies stay in place. There’s no second prompt.

## Done when

- [x] Record the choice for a stopped folder in the Files spec. Keep the source intact and avoid acting on another folder that now has the same name.

## Log

- 2026-12-24T01:59Z started
- 2026-12-24T01:59Z Kit T1164 can distinguish a failed creation from a folder that may already exist. Moving a confirmed folder to Trash would also move anything added there by another app. Never infer that the contents are disposable from the name alone.
- 2026-12-24T01:59Z asked: You stop copying a folder after 80 of 100 files arrive. What should happen to the 80 files? I recommend leaving the folder where it is and offering Show in Files and Move to Trash. That lets you inspect it first. Another app may have added files there, and moving the whole folder would include them. (1: Keep the folder and offer Move to Trash; 2: Keep the folder and only offer Show in Files; 3: Ask whether to keep it or move it to Trash each time)
- 2026-12-24T01:59Z This is the agreed interface for Kit to build. Production Files currently accepts only regular files for copying. The stop behavior remains open.
- 2026-12-24T04:21Z T1219 left two complete files after a third ran out of space. Retrying only the third left a fourth file untouched. An edited sibling survived. Track unfinished work at the folder level even when an individual Retry succeeds. The naming and cleanup choices stay open.
- 2026-12-26T12:10Z answered: I don't understand how you would offer Move to trash. Like a dialog or something on stop? And if they don't move to trash we just keep the 80 files? What do other systems do?
- 2026-12-26T12:13Z asked: After Stop, should Files keep the 80 completed files and show “Stopped · 80 of 100 copied” with Show in Files? No dialog would interrupt you. You could inspect the folder and move it to Trash yourself. An extra Move to Trash button on the stopped transfer would act on the whole folder, even if someone added files. (1: Keep completed files and show Show in Files; 2: Also offer Move to Trash on the stopped transfer; 3: Ask in a dialog each time)
- 2026-12-27T03:12Z answered: option 1 (Keep completed files and show Show in Files); Let's keep it the same dialog that transforms, not a new dialog on top.
- 2026-12-27T03:13Z The owner in T1170, 27 December 2026
  - “Let's keep it the same dialog that transforms, not a new dialog on top.”
  - Keep completed files and show the stopped result and Show in Files in the existing transfer.
- 2026-12-27T03:14Z D549 resolves Q533. The same dialog shows the final result and completed count. Show in Files checks the original folder identity. A missing or replaced destination cannot redirect the action. T1935 covers the private design comparison.
- 2026-12-27T03:14Z checked: Record the choice for a stopped folder in the Files spec. Keep the source intact and avoid acting on another folder that now has the same name.
- 2026-12-27T03:14Z done

## Result

D549 records the choice to keep completed files. The existing dialog shows the result and offers Show in Files. The current engine still copies regular files only.

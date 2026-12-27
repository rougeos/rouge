---
id: T2053
title: Files — Keep the Save draft when an external disk leaves
status: done
owner: apps-disk-chooser
area: apps
created: 2026-12-27
updated: 2026-12-27T12:53Z
parent: T2031
---

## Goal

A person has typed a filename in Save when the disk disappears. Keep the draft available without silently saving to Home or another disk.

Try this with the current Files request controller and generated data. Cover a pending replacement confirmation and return of a volume with the same name. Keep the T659 design round separate.

## Done when

- [x] Show whether the draft survives, the earlier confirmation ends, and Home stays available. Cover cancellation and a late answer during removal.
- [x] Distinguish a read-only destination from an unavailable one. Require an explicit new choice before confirming. Record which parts need Kit and a real portal.

## Log

- 2026-12-27T12:46Z started: Trying a generated Save request across drive removal, including unfinished typing, a delayed Replace answer and an explicit new destination.
- 2026-12-27T12:47Z Save already tracks the typed name separately from the check it starts after a pause. I will compare a missing folder in the current reader with an immediate removal notice in a private trial.
- 2026-12-27T12:48Z When a generated folder went missing and the current controller received a failed listing, it kept the typed name. Answering the earlier Replace prompt made no confirmation request.
  - I will check removal before the typing delay ends and during the final answer, with Home open at the same time.
- 2026-12-27T12:49Z In the trial, removal at 0 or 249 milliseconds kept the draft without reading the old name. Removal during the name check canceled it. An explicit choice of Home then worked.
  - A pending Replace answer had no effect on a new drive with the same name. The second drive needed its own Save and Replace. The other Home request kept its draft.
  - A delayed confirmation was released once. Cancel and caller withdrawal both settled before the delayed reply. It could not affect the next request.
- 2026-12-27T12:49Z checked: Show whether the draft survives, the earlier confirmation ends, and Home stays available. Cover cancellation and a late answer during removal.
- 2026-12-27T12:49Z Removing the drive after a simulated acceptance but before the folder check released that choice once. The old answer left the new draft alone.
  - A read-only folder stayed browsable. Only an explicit choice of a writable folder followed by Save confirmed. Home stayed independent. All 13 observed folder handles closed.
  - Two private replays matched with python3 -B build/t2053/replay. Kit still needs to report each opening and access change. Verify access and handoff with the real portal and removable media.
- 2026-12-27T12:49Z checked: Distinguish a read-only destination from an unavailable one. Require an explicit new choice before confirming. Record which parts need Kit and a real portal.
- 2026-12-27T12:53Z Reviewed the trial and replayed all nine cases. The results matched the recorded run. All 13 folder handles closed, with no requests or timers left.
  - Notify the chooser of removal before discarding the cache. Closing the cache alone leaves the chooser uninformed.
- 2026-12-27T12:53Z done

## Result

The existing chooser kept the draft and retired Replace when a folder read failed. With simulated disk notifications, an earlier reply could not save to another volume with the same name. The person had to select a writable location and confirm again. Home remained usable.
This trial did not grant access or write the file. Recheck notification and handoff with Kit, the portal and disposable media.

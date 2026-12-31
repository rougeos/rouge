---
id: T2177
title: Files — Let a running copy finish before moving window state
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:40Z
parent: T1207
---

## Goal

T2090 found that moving to a newer database version could prevent an older Files process from recording a transfer it had already started. Kit has since cleared the reserved store for use.

With generated databases and a recording transfer producer, have the older Files queue claim and finish a copy as a second opener tries the T2090 migration. Locate the earliest safe point for the change. Do not choose how to restore backups or what to show on launch.

## Done when

- [x] Compare a version change during a claimed copy with an opener that waits for the result. Read the final transfer and window records on reopen. Check that no copy starts twice.
- [x] Show what happens if an older writer arrives between checking for work and changing versions. State what Files can decide from the records alone and any need for help from the launcher.

## Log

- 2026-12-27T19:35Z started
- 2026-12-27T19:35Z Kit 43 uses a process lock on the data file, but allows several connections in one process. The queue holds no writer transaction during the copy. I will check the two situations separately, then recheck the late claim under the migration writer lock.
- 2026-12-27T19:37Z The T2090 handoff ran through the real Kit 43 LiveDb.openState with the small Kit SQLite extension on generated folders. Both windows and the saved placement fields matched after the move. The next checks put the real queue across that handoff and compare the T2151 version refusal.
- 2026-12-27T19:38Z With two connections in one process, both Kit 43 and T2151 saw a copied result in memory but left the saved row claimed at 3 of 12 after an early migration. Even resolving the producer before its answer was committed was too early.
  - A second writer turned zero outstanding requests into one before migration. A direct query after BEGIN IMMEDIATE caught the late claim. Deferring the move until the answer was committed preserved all 12 bytes of recorded completion.
  - Both windows matched on two reopens of each of six cases. Each recorded one start and zero replays.
- 2026-12-27T19:38Z checked: Compare a version change during a claimed copy with an opener that waits for the result. Read the final transfer and window records on reopen. Check that no copy starts twice.
- 2026-12-27T19:39Z The second process got SQLITE_BUSY during the copy and again after the answer while the first process still held its connection. After close the second process moved both windows and preserved the answer.
  - The SQLite snapshot had the exact same claim as the live copy. It still said claimed after the original finished. The fresh session could not claim it. With no confirmation of an upgrade, both old windows and the record remained untouched.
  - A writer arriving inside the migration lock was busy and the version check refused it after commit. I am checking whether holding the lock just to look for work can itself cost the older writer its answer.
- 2026-12-27T19:39Z A writer lock for inspection alone can lose an answer. With two connections and the opener paused after reading the claim, the older queue tried to save once and got SQLITE_BUSY. Rolling back the opener left version 7 with only the claim.
  - Stop admission and drain the older queue through its committed answer before taking the migration lock. Keep a single startup owner. If another process owns the data store, defer until release. A restored claim by itself says nothing about liveness or outcome.
- 2026-12-27T19:40Z The existing Finish reply to Quit refused a late admission. The recording host received Quit after the database showed answered. Closing that owner before migration preserved the result.
  - All 13 cases passed with 11 recorded starts and zero replays. Replay with python3 -I -B -S build/t2177/replay.py. Twelve moves preserved both windows on two reopens. The unconfirmed snapshot stayed at version 7.
  - The process check used ordinary Kit locking and a shorter opening deadline. Ask the launcher to let the prior process finish and release the file. Multiple connections in one process need one startup owner. This used generated Mac databases and a recording host, with no real copy or installed launch. Ready for review.
- 2026-12-27T19:40Z checked: Show what happens if an older writer arrives between checking for work and changing versions. State what Files can decide from the records alone and any need for help from the launcher.
- 2026-12-27T19:40Z A second guarded run produced identical outcomes for the 13 cases and the three process probes.
- 2026-12-27T19:40Z I replayed all 13 cases. All 11 recorded starts ran once, with no replay. The results matched apart from build time.
  - Files keeps an observed completion in memory even if storing the answer fails. Check the committed result itself. Taking a write lock to inspect the claim while the old queue still runs can prevent that write.
- 2026-12-27T19:40Z done

## Result

Stop new requests to the old queue and let it finish saving its results. Wait until the old process has released the database before moving the windows. Within one process, give startup to one owner.

The generated trial kept both windows and the recorded completion in that order. A restored claim alone could not say whether the copy ran. It must never start the copy again. The trial used a recording host and producer on macOS. Installed upgrades and real transfers remain to be checked.

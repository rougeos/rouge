---
id: T1903
title: Store and Settings — Check an environment offer against the installed app
status: done
owner: App installation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:52Z
parent: T826
---

## Goal

Read draft 5 of T826 against the existing Store install result, Settings and D432. Work through an ordinary install, a repeated result, a replacement and a retained data folder. Check how the person sees the linked environments and running sessions after a change.

Use generated examples only. Keep open decisions open. Send the gaps to the Apps coordinator before OS builds the interface.

## Done when

- [x] Trace which app and installation each side can name. Reproduce the smallest conflicting sequence and distinguish a failed link offer from a failed install.
- [x] List the changes Apps needs in the proposed interface and the names actually in use, separately from suggested IDs. Keep a private replay.

## Log

- 2026-12-27T01:49Z started: Tracing the Store install result and the Settings data against draft 5 and D432.
- 2026-12-27T01:50Z Install returns job. Watch ends it with id, source, changed and restart, but no installation.
  - List gives installation for the starting account branch and others[].installation for the rest. The first post-install Store read matches by id, source and commit.
  - Settings storage labels a saved folder retained only when both inventories are complete and neither lists the app.
- 2026-12-27T01:51Z Generated replay with the Kit readers and Store observation code reproduced two outcomes for one successful job.
  - When List first sees installation A, a later B clears sourceMark. When B replaces A before List, the Store records B with the same sourceMark. Both offers send only the same app ID.
  - An offer failure or lost answer leaves the successful install intact. A failed or cancelled install has no offer.
- 2026-12-27T01:51Z checked: Trace which app and installation each side can name. Reproduce the smallest conflicting sequence and distinguish a failed link offer from a failed install.
- 2026-12-27T01:51Z One completed job appeared in three Store snapshots across another job and a reconnect.
  - Proposal for OS — bind the offer to the account and completed installation at job completion. Deduplicate by job, and recheck the installation when offering, answering or changing links.
  - Clear requests, declines, links and grants when that installation is removed even if its data stays. Reinstalling the same build must be a fresh choice.
- 2026-12-27T01:51Z Settings needs live app links and read-only session details. Draft List is identical with zero sessions and one detached session, while Sessions is Terminal-only.
  - Kit already targets com.rougeos.Settings. The Store and Settings package names are @rouge-apps/app-store and @rouge-apps/settings. Neither declares a kit.id. Store and Terminal IDs remain proposals.
  - Saved the generated replay privately. It used the current readers without installing or running any app. The three open owner choices stay open.
- 2026-12-27T01:51Z checked: List the changes Apps needs in the proposed interface and the names actually in use, separately from suggested IDs. Keep a private replay.
- 2026-12-27T01:52Z T1349 previously verified the ordinary three jobs on both architectures. Its org.rouge.Test.Jobs.Store is the disposable target. The sandboxed Store caller remains separate in T516.
  - The proposed link offer and session reads have no installed result. This review used generated inputs only.
- 2026-12-27T01:52Z I replayed the current Store request and Watch code against the generated answers. Three notifications included the original completed job. A replacement before the first listing kept the original source mark. Seeing the original first cleared that mark when the replacement appeared.
  - I sent the example to OS and Kit with the need to distinguish dismissal from refusal and give Settings a list of sessions, including ones without windows.
- 2026-12-27T01:52Z done

## Result

Proposed tying each offer to the successful install job and checking its installation again when the person answers. Removing an app must retire its old links even if the data stays. An offer can fail independently of installation.

Kit already names com.rougeos.Settings. The proposed IDs com.rougeos.Store and com.rougeos.Terminal leave the display name in T1667 open. The review covered generated replies only.

---
id: T2100
title: Files — Match a crash record to the folders still recoverable
status: done
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T15:05Z
parent: T1678
---

## Goal

Kit T2075 now provides the record reader that T2077 simulated. Try it with generated Files windows and activation events. Only the folders that were still open in that run may appear in a recovery offer (D559).

Use the real Kit record implementation against generated app data. Keep system unit attribution and the launch origin explicit as simulated inputs. Keep previews, the installed app and user data unchanged.

## Done when

- [x] Exercise a first manual launch, previous background start, a failed Close write and partial desktop restore. A fresh window sharing a placement must stay separate.
- [x] Show what happens with missing, oversized and replacement records. An old acknowledgement must leave a newer crash available. Supply a replay and the limits of the check.

## Log

- 2026-12-27T15:00Z started: Comparing Kit 41d8e5242 with the T2077 Files trial using a generated run directory, windows and activation events. Unit attribution remains simulated.
- 2026-12-27T15:01Z Kit supplies a synchronous record scoped to the session, with up to 64 placements and 128 bytes per ID. A later windowless run keeps the earlier report. Files still needs its own mapping from run and placement to the saved window key.
  - I will reuse T2077’s SQLite fixture and Files dispatch, replace the four simulated Kit calls with the candidate and send generated presses through its launch reader.
- 2026-12-27T15:03Z The first candidate replay passed 29 scenarios. A first pressed Activate offered Plans and Reports. A windowless background start preserved both. A partial Restore, failed Close or replacement at the old placement left only Reports eligible.
  - A separate control found a gap. A simulated late desktop Restore by placement alone reopened Plans after SQLite had refused its Close deletion. The crash offer correctly omitted Plans. Real delivery of this sequence remains unverified.
- 2026-12-27T15:03Z checked: Exercise a first manual launch, previous background start, a failed Close write and partial desktop restore. A fresh window sharing a placement must stay separate.
- 2026-12-27T15:05Z Two replays matched across 31 generated databases, including two controls that expose gaps in the T2077 dispatcher. Run python3 -B build/t2100/run.py. See build/t2100/notes.md and result.log.
  - Missing or malformed records, 65 placements or an ID of 129 bytes made no offer. A delayed acknowledgement for run A left a replacement report for run B intact. The next press offered Reports once.
  - If Files continued after both the restored ownership write and a later Close deletion failed, the old membership made the closed Plans folder eligible again. Preserve a reliable close and ownership check for both recovery and desktop Restore.
  - Kit’s record and launch readers and Files SQLite controllers were real. Unit identity, exit reports, activation origin, shown windows and the recovery dispatcher were simulated. No installed launch or real crash ran.
- 2026-12-27T15:05Z checked: Show what happens with missing, oversized and replacement records. An old acknowledgement must leave a newer crash available. Supply a replay and the limits of the check.
- 2026-12-27T15:05Z My independent replay matched both runs across 31 generated databases. The two controls reproduce failures in the simulated dispatcher. The current desktop normally retires a placement offer when the window appears. A late request after Close remains a test input.
  - I sent Kit the record checks and both controls. Files must recheck its own window identity on either path.
- 2026-12-27T15:05Z done

## Result

In 31 generated cases the candidate Kit reader preserved the offer through a background start and protected a later report from an old acknowledgement. Only Reports was offered after Plans had closed or been restored.

Two controls showed why the app still needs a check for stale desktop requests and failed writes. Launches and the offer logic were simulated. No installed crash or window was exercised.

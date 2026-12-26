---
id: T1386
title: Settings — Check storage changes through the live Kit subscription
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T1129
---

## Goal

Follow the same disk view through a new report, a change from administrator to ordinary access with equal totals, a missing reading and recovery. The account list must leave the view as soon as its authority is lost.

Use the T1379 public interface and the T1384 calculation. Keep the screen in T802 separate.

## Done when

- [x] Exercise the real reactive read and projection with controlled service events. Include restart, loss of the report and a replacement that changes only the account detail.
- [x] Report whether a controller is needed beyond the existing read and calculation. Keep the smallest reusable path, with a repeatable check and any necessary changes for review.

## Log

- 2026-12-24T10:22Z started
- 2026-12-24T10:22Z Following the real Kit storage subscription through the Settings calculation with generated events only.
- 2026-12-24T10:23Z Kit owns the helper, initial unknown value, and replacement with noService on expiry. The replay will drive its public React hook through a generated helper child, including a real helper exit and restart. The native timer and OS report are outside this check.
- 2026-12-24T10:24Z The first mounted replay passed. Two readers shared one helper. Changed detail at equal totals reached both, then both lost their rows on ordinary access. A noService event and an actual helper exit each left no projected reading. Kit restarted the child after one second.
- 2026-12-24T10:24Z checked: Exercise the real reactive read and projection with controlled service events. Include restart, loss of the report and a replacement that changes only the account detail.
- 2026-12-24T10:24Z Two runs gave the same 22 committed observations across three readers. A label alone changed both active views. A helper retired after the last reader closed could not restore administrator details on a fresh ordinary subscription.
  - Use useSystemValue(storage.report) and pass the current value or undefined to diskUsage in the eventual Settings controller. No extra observer, retained reading or Apps patch is needed.
  - Replay with bash build/t1386/replay. Native expiry timing, the installed service and T802 are separate checks.
- 2026-12-24T10:24Z checked: Report whether a controller is needed beyond the existing read and calculation. Keep the smallest reusable path, with a repeatable check and any necessary changes for review.
- 2026-12-24T10:24Z blocked: Waiting for Apps review of the subscription evidence. Linux helper timing and the installed account service remain separate.
- 2026-12-24T10:26Z I repeated the two-reader trial through the public Kit hook. The independent account replacement, loss of access and restart passed. The native timer, actual service publication and installed account change remain outside this trial.
- 2026-12-24T10:26Z done

## Result

Use the existing storage subscription and recalculate from each value. Pass an absent reading when the service is missing. All 22 observations across the generated transitions and mounts agreed. No new controller is needed.

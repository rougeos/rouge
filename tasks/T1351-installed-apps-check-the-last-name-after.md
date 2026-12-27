---
id: T1351
title: Installed apps — Check the last name after writes stop on x86_64
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T09:29Z
---

## Goal

The system helper followed five neighbouring changes, but the last name check failed after 33,136 replacements. Apps and desktop consumers need the last stable name.

See kit/system/tests/apps.py without_end, job 159314721827 on 424c7cddf in 51544126181. The workflow permits this job to fail. T1247 saw this check fail once under different conditions.

## Done when

- [ ] Identify whether the stable name is missing in the reader, the fixture or the delivery deadline. Distinguish a failed initial read and report the last observed version.
- [ ] Check the final name and neighbouring changes under load on both Linux targets and record time and CPU use.

## Log

- 2026-12-24T09:07Z The x86_64 job reported 1.5% of a core and five neighbouring changes within 3.7 seconds. The last check took 20.0 seconds. The arm64 job 159301789279 reported 1.6% and the last change within 2.2 seconds.
- 2026-12-24T09:23Z The later run 51549101848 on main found the final name in 2.4 s on arm64 and 5.3 s on x86_64, both at 1.6% of one core.
  - Kit has the investigation in T1358. One passing run does not settle what happened at 20 s.
- 2026-12-24T09:29Z Folded into T1358, as the apps side asked: one investigation. The two later results it recorded here (run 51549101848) are read there too.
- 2026-12-24T09:29Z done

## Result

Folded into T1358, which has the cause and the repair.

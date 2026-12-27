---
id: T2018
title: Apps — Check existing preview scripts for unexpected Mac builds
status: done
owner: Apps preview review
area: apps
created: 2026-12-27
updated: 2026-12-27T09:30Z
parent: T1873
---

## Goal

Kit T2014 changes the off-screen canvas command on its combined branch. Check which existing Apps design branches still use a command that can compile when the cached module does not match. Distinguish the owner’s Open Preview from the off-screen command.

Read source and task metadata only. Leave the previews intact. Do not start a canvas, build or install.

## Done when

- [x] Trace the commands in current Apps previews. Count the branches that have the new guard, use the earlier behavior or could not be read.
- [x] Prove on a disposable mismatched module that the new command stops before building. Use inert substitutes for any build or display commands.
- [x] Report the effect on existing previews, the safe way to check them and any follow-up for Kit.

## Log

- 2026-12-27T09:27Z started
- 2026-12-27T09:27Z Compare current Apps preview scripts with Kit 395d6509d. Separate the live Open Preview route and the snapshot command. Use only disposable script copies and inert substitutes for the check.
- 2026-12-27T09:27Z The two snapshot commands both call build-mac. The new one sets KIT_ADDON_NOBUILD by default, and the refusal is inside that helper. Testing the two script copies with only the refusal fragment in an inert helper and no package, compiler or rendering commands.
- 2026-12-27T09:28Z The disposable guard check is prepared. Mac pressure rose to warning before the test, so its gate exited 75 without starting either script. Holding the replay for normal pressure.
- 2026-12-27T09:28Z Read all 21 open Apps canvas branches, covering 69 entries. None has T2014’s snapshot guard. Twenty request reuse and can still compile on a miss. T658 calls the build step without even requesting reuse. No preview was opened.
- 2026-12-27T09:29Z Open Preview starts the main launcher and then the branch’s focus-mac with reuse. Direct open-mac is separate. Both can still build on 395d6509d.
  - T496’s local lookup and T658’s local fast path do not prevent fallback. Older build-mac scripts ignore KIT_ADDON_NOBUILD. The iteration tool checks canvas src only, so a dev change does not flow into existing rounds that way.
- 2026-12-27T09:29Z checked: Trace the commands in current Apps previews. Count the branches that have the new guard, use the earlier behavior or could not be read.
- 2026-12-27T09:29Z At normal pressure all ten disposable checks matched. In both simulated checkout modes, 19643f6c6 reached the compilation stub on a mismatch. In 395d6509d a default mismatch exited 1 before that stub, including with inherited zero flags. Explicit --build reached the stub. A matching module reached only a render substitute.
  - Both snapshots call the helper. Only its refusal fragment ran within the stand-in. Module matching and display were simulated. This check makes no claim about package preparation or Open Preview. Replay and results are in build/t2018-probe.
- 2026-12-27T09:29Z checked: Prove on a disposable mismatched module that the new command stops before building. Use inert substitutes for any build or display commands.
- 2026-12-27T09:30Z I traced the Tasks button to preview-mac in the main checkout. It delegates to focus-mac in the branch. All 17 retained Apps logs reported native module reuse. Seven match the branch named now. Ten describe earlier branches and four tasks have no log. This does not rule out a future build.
  - I checked the guard and repeated the ten isolated cases. All ten results matched. Kit knows about the older branches. They need the paired snapshot and build helpers for the new default to apply.
- 2026-12-27T09:30Z At normal pressure I checked the stored modules with each branch’s addon-inputs. Thirteen matched their own copy and eight found a match among the locally shared copies. T658’s older matcher compares the recorded inputs only. No preview, package preparation, fetch or native build was needed.
  - On the older branches, check for a match before taking a picture and request reuse explicitly on T658. A failed check means defer the picture or use a branch with both updated helpers. The match can change if the sources or cached files change.
- 2026-12-27T09:30Z checked: Report the effect on existing previews, the safe way to check them and any follow-up for Kit.
- 2026-12-27T09:30Z done

## Result

All 21 Apps preview branches have older scripts. All had a local match at the time of review. Kit’s new safeguard covers off-screen snapshots with both updated helpers. The live Open Preview command still permits a build. No preview or setting was changed.

---
id: T436
title: Checks: two branches that each add a behaviour part no longer conflict
status: done
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T10:46Z
---

## Goal

Every branch that adds a behaviour check edits the same two lines: the list of parts in the behaviour script and the part's place in the shards file. Two such branches always conflict.

Measured on 2026-12-22: four landings in one evening (T384, T390's neighbours, the live queries, T410) each needed a merge of main and another full run, or a conflict resolved by hand at landing, for nothing but those two lines. A full run is about 18 minutes of an agent's wait.

What would lift it: a part declares itself (its name, its shard) in a file of its own or in its check's file, and the list and the shards are read from those, so that two new parts never touch the same line.

## Done when

- [x] Adding a behaviour part touches no line that another new part touches; shown by merging two branches that each add one.
- [x] The shard check still holds that every part is in exactly one shard, and the three shards' measured times are unchanged.
- [x] Checked by the coordinator and on main; kit/docs/ci.md says how a part is added.

## Log

- 2026-12-22T05:20Z started
- 2026-12-22T05:27Z Iteration 1: ea8f27fa on kit/t436-parts, [skip ci].
  - Each part is a file packages/components/test/parts/NNN-NAME.sh: 'part NAME SHARD' (a file may declare several, like 010-components.sh: main, menus, desktop, tables), an optional build() run before the session for the parts that run, and run(), whose status is its failures.
  - Files run in their names' order. 990-blur.sh is last because it takes the keyboard away.
  - tasks and worker keep their shard in shards.py's STANDALONE, as stages of their own.
  - tests/ci/behaviour-shards and behaviour.sh's parts=() are gone. live-query's build moved into its file.
  - shards.py reads the declarations. Its check also holds that they are what behaviour.sh --list gives. A part declared twice fails and names both files.
  - Docs: kit/docs/ci.md 'The behaviour shards', making-an-app.md, README.md, packages/components/README.md, agents/ci.md, suite.sh, kit.yml comments, changes.md.
  - Checked:
  - Shown locally: two throwaway branches from ea8f27fa that each add a part file (430-demo-a in shard 2, 430-demo-b in shard 3) merged with no conflict, and shards.py check passed with 50 parts. Branches deleted, never pushed.
  - Probe of a duplicate and a missing shard: both FAIL with the file named.
  - Remote run on ea8f27fa: shards.py check PASS, 48 parts in 3 shards, the same members as main's shards file.
  - behaviour.sh --only live-query,caret,blur exit 0: live-query's own build ran, caret's two scripts ran, blur ran last.
- 2026-12-22T05:55Z Run 50982065061 on ea8f27fa (dispatched, painter on): one FAIL, animated-number.burst.never-blank on arm64 shard 3. That is the known flake of T433, in the same place in shard 3's order as before.
  - The shard guard has no other problem: every shard ran the parts it was given. Shard 1's counts match T416's run (572, 105, 11).
  - x86_64 green. Shards 12m32s, 10m59s, 10m43s.
  - Then, on kit/t436-parts:
  - 058c3853 merges main, with T417's workflow. Main's new part flick became 295-flick.sh with its own build(), so behaviour-shards stays deleted.
  - behaviour.sh prints each part's own time.
  - 5126acec adds the fourth shard, its own commit as the coordinator asked. The split, from the parts' times summed from runs 50982065061 and 50980107498:
  - 1: main, menus, tables, prototypes-settled, shell, worker
  - 2: lists, the compositor parts, settled, switch, canvas-pan, cross-fade
  - 3: prototypes, windows, motion-set, shell-appearance, animated-number, tasks
  - 4: the rest, blur last
  - Each is estimated at 500 to 520 s.
  - The cost, measured: a shard job takes 19 to 21 s to reach the suite and about 25 s more for the builds and session, so about 45 s of runner time a run on each architecture, plus two jobs at once against the limit of 60.
  - kit.yml's three matrices get behaviour-4. The docs count 17 jobs on main and 9 on a branch.
  - Pushed at 05:55:51; its run is the check.
- 2026-12-22T06:17Z Run 50985413477 on 5126acec, the first split into four: arm64 all green. Runners were short; the tests waited 0.5 to 3 min after the build.
  - Jobs: shard 1 6m46s, shard 2 8m43s, shard 3 12m13s, shard 4 8m35s. Conformance 11m58s, unit-pictures 9m22s.
  - The parts' own times (the new line) showed my estimates off. prototypes takes 259 s, not the 95 s in ci.md's 2026-12-17 table. Shard 3 summed 597 s plus tasks 88; shard 1 only 326 plus worker 24.
  - x86_64 was cut short by my next push. It had started 'after arm64' at 06:16:14, as T417 does.
  - Then 9e65e540 merges main with T418. The shards file conflict resolves to the part files; T418's placements give way to the four shards.
  - 96a89310 [x86_64] evens the four by the measured times: windows (142 s) to shard 1, animated-number (63 s) to shard 4.
  - Sums: 492, 469, 480 and 520 s, plus about 25 s of builds and session each.
  - ci.md has the table of every part's time.
  - Pushed at 06:17:40; its run is the exact-head check on both architectures.
- 2026-12-22T06:32Z Run 50988846119 on 96a89310 [x86_64], the exact head: arm64 all green. Push at 06:17:40, last arm64 result at 06:32:12: 14.5 min.
  - build 3m15s.
  - Shards 8m36s, 8m49s, 8m59s and 9m36s (12m32s, 10m59s and 10m43s with three).
  - unit-pictures 9m32s, conformance 10m54s. Conformance now ends the run, so the shards are no longer the bound.
  - Shard guard PASS.
  - build (x86_64, after arm64) started at 06:32:15, as T417 does. Its result is still to come.
- 2026-12-22T06:51Z Run 50988846119 on 96a89310: green on both architectures.
  - arm64: the last result came 14.5 min after the push. Shards 8m36s, 8m49s, 8m59s and 9m36s. Conformance 10m54s is now the longest job.
  - x86_64 ran after arm64 (T417): build 06:32:15 to 06:38:04, tests to 06:49:31. Shards 9m29s, 8m28s, 9m19s and 9m37s, conformance 11m25s, unit-pictures 9m57s.
  - Item 2 as written ('the three shards' times unchanged') was for T436 alone. The fourth shard, which the coordinator asked for in T436, changes them by design. The shard check holds: 49 parts in 4 shards, each in one, guard PASS.
- 2026-12-22T06:51Z checked: Adding a behaviour part touches no line that another new part touches; shown by merging two branches that each add one.
- 2026-12-22T06:52Z Ready on its branch (head 96a89310, run 50988846119 green on both architectures): with four shards the last arm64 result comes 14.5 minutes after a push, the shards between 8m36s and 9m36s.
  - Held by the coordinator to land last of the branches in flight: three of them add a behaviour part and have their runs in progress, so landing this first would cost each of them a merge and a run; landing it last costs one merge here.
- 2026-12-22T09:00Z Merged main (T440 at 74b72dee) into kit/t436-parts as 95477a76, not pushed yet: it waits for T438's landing run to end.
  - New part files: 175-shell-feed.sh (T431, shard 1), 292-closing.sh (T432, shard 2, under our compositor), 430-back-to-back.sh (T440, shard 3, 36 s). Each builds its own test app.
  - T440's guard (a script that stops says so) is now `stopped` in behaviour.sh, around every part's run(); it finds the script's name in run() itself. Tried on four fake runs: a traceback, FAIL lines, a timeout, a pass.
  - tests/ci/behaviour-shards had come back in the T418 merge (9e65e540) though nothing read it; deleted again.
  - closing.py: its UNJUDGED and FAIL texts, and its docstring, now say what flick.py says (T437: arm64 in the workflow).
  - Docs: a branch run is now 10 jobs (T437's compositor plus a fourth shard), 17 on main.
- 2026-12-22T09:29Z Pushed 95477a76 [x86_64] after T438's run ended; run 51022557418 in progress.
- 2026-12-22T09:31Z Merged kit/t438-speed-gauge into kit/t436-parts (coordinator's plan: one landing run for both) as dce716d3 [x86_64]; no conflict. Run 51022860708 is the landing run for T436 and T438; 51022557418 is superseded.
- 2026-12-22T10:11Z Landing run 51022860708 (dce716d3, with T438) green on both architectures.
  - Shard check (arm64): 4 shards, 1665 PASS, 0 FAIL, 3 KNOWN (back-to-back's T444 ones), 0 UNJUDGED. No 'FAIL stopped.' line in any shard.
  - Parts a shard and arm64 job times: 1, 8 parts (7 + worker), 9m27s; 2, 14 parts, 9m09s; 3, 5 parts (4 + tasks), 9m39s; 4, 25 parts, 10m04s. Conformance 9m59s. x86_64 shards 8m03s to 10m15s.
  - closing ran under our compositor on arm64 (closing.ours.* PASS) in 3 s; back-to-back 36 s, 6 PASS and 3 KNOWN; shell-feed 5 s.
  - Push to arm64's last result 16m05s (build 5m06s); to x86_64's last 30m48s.
  - Jobs: 18 ran (with macOS and [x86_64]); a branch without them is 10.
- 2026-12-22T10:12Z The landing run for this and T438 together (51022860708 on dce716d3) passed on both architectures, as reported: four shards, 1,665 PASS, no FAIL, nothing UNJUDGED; arm64 verdict 16 minutes after the push, x86_64 at 31.
  - Not landed on it: the coordinator landed the fonts fix twelve minutes before the run ended, and it touched the very files this change replaces, so the branch no longer merges. The coordinator's ordering fault. The branch merges main once more and runs once more; nothing else of kit lands before it.
  - The command system's branch (T094) merges this branch's new head and runs in parallel, so that it can land right after without a third run.
- 2026-12-22T10:13Z Merged main (318841ca, T371 fonts) as e82ee46e [x86_64]; run 51031106516 is the landing run for T436 and T438.
  - image-fonts is a part file, 225-image-fonts.sh, in shard 2 (the shortest: 9m09s arm64, 8m03s x86_64).
  - kit.yml's fonts step now reads its shard from that file, so moving the part moves the fetch; a missing declaration fails the job.
  - Head given to t094-commands before the run.
- 2026-12-22T10:46Z Landed on main as 50ee45c4 with T438, from run 51031106516 on e82ee46e, read by the coordinator on both architectures: four shards, no FAIL, no part stopped early; the fonts part and its fetch in the second shard; back-to-back and closing passing in their shards. Time to an arm64 verdict about 16 minutes from the push.
- 2026-12-22T10:46Z checked: The shard check still holds that every part is in exactly one shard, and the three shards' measured times are unchanged.
- 2026-12-22T10:46Z checked: Checked by the coordinator and on main; kit/docs/ci.md says how a part is added.
- 2026-12-22T10:46Z done

## Result

Each behaviour part is its own file that names its shard, on main as 50ee45c4.

Two branches that each add a part no longer touch the same lines: the command system's branch added one on top of this with no conflict in the checks' files. The workflow runs four shards (the task said three; a fourth was added so that none runs past the conformance job) and its own check holds that every part is in exactly one.

Read by the coordinator in the landing run on both architectures: no FAIL, no part stopped early, an arm64 verdict about 16 minutes after the push. kit/docs/ci.md says how a part is added.

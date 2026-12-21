---
id: T294
title: Kit CI: the lists of behaviour parts conflict on every landing; one part a line
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T23:39Z
---

## Goal

Three landings on 2026-12-21 (the animated number, the dialogs, the canvas reload check) each conflicted with main in the same two places: the one line that lists the behaviour parts in packages/components/test/behaviour.sh, and the one line of shard 2 in kit/tests/ci/behaviour-shards.

Every branch that adds a behaviour check adds a word to the same line, so any two such branches conflict, and each costs an agent a merge and a second run, or the coordinator a hand resolution.

To do: one part a line (or one file a part) in both places, so that two branches adding parts merge without conflict; the check that every part is in exactly one shard stays.

## Done when

- [ ] Two branches that each add a behaviour part merge with no conflict (shown with a test merge)
- [ ] The partition check and the workflow's shards are unchanged in what they run

## Log

- 2026-12-21T04:30Z assigned: coordinator
- 2026-12-21T05:20Z Add to this task: rebalance the shards. Since the motion part landed (T291), the second behaviour shard takes about 19 minutes against 12 for conformance, so it sets the length of every run (measured on run 50731240791). A third shard, or parts moved, so that no job is longer than conformance.
- 2026-12-21T05:49Z Add to this task, from the base system's coordinator (2026-12-21): desktop.yml line 43 and kit.yml line 260 run a bare apt-get update, which fails a job when any source the runner image lists answers badly (it failed one of the image branch's jobs today on a 403). Its os/tools/ci-apt-update (sets aside every source that is not Ubuntu's, three tries) lands with its next push to main; call it in place of those lines.
- 2026-12-21T06:16Z Done on main (4a2c6d0a): kit.yml and desktop.yml call os/tools/ci-apt-update instead of a bare apt-get update. Left on this task: the lists one part a line, and the shards rebalanced.
- 2026-12-21T07:15Z A cut to add (seen 2026-12-21, T283): a run of 12 jobs and about 25 minutes was lost to the component-structure test, which takes seconds and needs no build, because it runs inside the unit-pictures job after the build. Run it in the planning job, or as a job of its own that needs nothing, so a section out of order fails the run in its first minute.
- 2026-12-21T08:56Z canvas.switch fails on the Panning entry's first switch (about 6.3 frames against a limit near 6) for the third time on an idle runner: runs 50745680266/50749447131 (arm64, passed on rerun) and main's 50756937254 (x86_64, 2026-12-21). Three times on one entry is not variance: the entry's first switch is slow, or the limit is at its edge. To look at with the timing checks.
- 2026-12-21T09:36Z From the notifications round (T203, 2026-12-21): the off-screen snapshot tool times out on any entry that starts with a menu open (Menu isInitiallyOpen; reproduced with a bare entry in two packages; the library's own Menu entry renders). The agent's guess: the modal menu takes the snapshot's own 'next' press. It would block the pictures job for such an entry: to fix in the tool (advance without a press) before that round's verification.
- 2026-12-21T10:07Z An intermittent check in the compositor's suite, from the display scale agent (2026-12-21): on run 50765731606 the stuck-window step failed once on GLES (S1, pass 2, fault 1: the popup refused at creation), then passed on the re-run and 3 of 3 on the remote machine on the same tree. Seen once; to look at if it comes back (a timing dependence in the check, or a real race in the popup's refusal).
- 2026-12-21T10:44Z The intermittent stuck check on GLES (S1 pass 2 fault 1) is explained by the display scale agent: the check clicks through the control socket and at once asks the probe for a popup grab on its last serial; the control's answer leaves before the click's events are flushed to the client, so a slow probe takes an older serial and the grab is rightly refused. A race in the test; fixed in the probe with a roundtrip before the grab (in the display scale branch, 6a0b0542). It had failed 2 of 3 runs there.
- 2026-12-21T11:34Z Bottleneck seen 2026-12-21 at 11:19Z to 11:35Z: the remote build machine's queue. Five kit jobs queued behind two slots (probe ablations of the fork's patches, the animated number's suite running since 11:06Z, the port's compile check queued 16 minutes without starting). Six agents now use a machine sized for two jobs. Ruling given: an agent that finds the queue longer than its job goes to the workflow at once (the rule already says never to wait on the remote). What would lift it: a third slot there if the macOS test VM's share allows, or the larger Linux machine the owner mentioned.
- 2026-12-21T11:42Z Read at 11:43Z: the remote queue was not stuck. Both slots were held by one agent's two long runs (the fork's patch probes, since 11:16Z), with four agents queued behind. Rule given: one agent holds at most one remote slot while others are queued. The tool could enforce it (a per-branch-family limit) at the weekly review.
- 2026-12-21T12:30Z Measured at 12:31Z on a branch run (50795620831, created 11:59Z): its second behaviour shard started at 12:14Z, eight minutes after the other test jobs' start, and the run is past 30 minutes where 15 is usual. Cause: runners, not the suite; a dozen kit branches pushed within the hour (design rounds going to verification, three landings on main, the port) plus two base runs. Nothing to fix today; if it repeats daily, the cut is fewer full runs per branch (a targeted remote run for the first proof, one workflow run to land), which the queue on the two remote slots works against: a third remote slot is the lever, and it is the owner's machine to give.
- 2026-12-21T13:15Z A hung step found by reading a slow run (2026-12-21): the play image's base run sat 38 minutes in one job's artifact download (integrity graphics, 13 minutes in the previous run), every other job green. The coordinator cancelled the run and ran only that job again; without that it would have failed at the job's 60-minute limit. Said to the OS coordinator: a time limit and a retry on the download steps.
- 2026-12-21T15:34Z Bottleneck seen 2026-12-21, by reading run times: the compositor's workflow now takes about 20 minutes a run (18, 19, 20 and 20 minutes on four green runs this afternoon), where the working rules still say 'a few minutes'. It grew with the display scale's checks and the session checks, which run on both renderers.
  - It also runs on kit branches that only merged main (kit/t313-now-playing, kit/t343-autocorrect-rule, kit/t344-overlays-motion today), because the merge commit brings the compositor's files into the push: 20 runner-minutes each for a tree main already checked.
  - It now sits on the critical path of the play image: the third push waits for main's run on the session-start fix.
  - To do at the next performance review, or sooner if it blocks again: split the checks into two jobs by renderer; skip the workflow when the compositor's tree equals one a green run already covered.
- 2026-12-21T16:34Z Bottleneck, 2026-12-21: an agent's turn can hang inside a tool call (here a picture read), and a message sent to it only queues for its next tool round, so the first wake-up at 16:10Z did nothing and 26 more minutes went by. Since then: when the stalled-agent watch fires for an agent with no process of its own running, the coordinator stops and resumes it at once instead of sending a message.
- 2026-12-21T16:50Z Bottleneck, 2026-12-21: behaviour-2 on arm64, the shard that bounds every kit run's verdict, took 21m11s on main (run 50838123401, components stage 1271 s), against the 14 to 15 minutes written in the working rules on 2026-12-18. To find: which parts grew (the shard has gained about ten parts since), and whether a third shard brings the verdict back under 15 minutes.
- 2026-12-21T22:54Z Product figure for the weekly performance review, from T356's traces: switching to the canvas's heaviest entry builds 1,667 elements in 39 ms of React render on a CI arm64 core (about 23 microseconds an element), half of the whole switch; a young-generation collection of 2 to 7 ms falls in most such switches.
- 2026-12-21T23:39Z Bottleneck found 2026-12-21 23:40Z: the coordinator's board watch could not wake it. Its filter (dropping 'new' lines of tasks the coordinator had created) ran through the harness's shell function for grep, which held every line until its input ended; measured: a line arrived after 4 s when the input closed, and at once through the system's own grep. The owner's answer on T106 sat about a minute and the owner said so. Not known how long the watch had been deaf: at least since the session's restart at 22:30Z; no other answer was waiting when checked. Fixed (the system's grep), tried with a test line, and written into AGENTS.md's rule.

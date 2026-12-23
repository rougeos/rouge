---
id: T584
title: Launch serving: bounds against one misbehaving local client
status: done
owner: launch agent
area: kit
created: 2026-12-22
updated: 2026-12-23T08:35Z
---

## Goal

From the second outside reader's second look at the launch work (T558): four ways one local process of the same user, not sandboxed, can keep an app's launches from being served. None gives it anything it could not do by killing the app, so they did not hold T558; each is a bound the code's comments claim and does not have.

- Reading a caller looks for a file under the caller's own root with no time limit: a caller whose root never answers holds the serving thread for as long as it lives.
- The limit on questions about callers is one for all callers, and only refused callers are remembered: a flood of calls from one connection uses it up for everyone.
- An open is judged on the serving thread for up to ten seconds, and an activate behind it waits past its own two.
- A start with no window that finds its name held by a process that runs none of the app's code (a start whose calls were refused, waiting its quiet time) is told all is well and ends; the app is then not running.

Also from that look: a message that is no launch at all (a ping, an introspection) to a stopped app's name starts it as a start by hand does, with its window.

## Done when

- [x] The caller's read is bounded off the serving thread; a caller that was allowed is remembered by its unique name and costs no question again; a check for each
- [x] A slow open does not hold an activate past its bound: the design chosen and written first (judging off the serving thread, or one open in flight with the rest refused at once)
- [x] A start with no window reaches a process that holds the name without the app's code, and is sent again when that process is ending: the call it uses named with its licence to exist, since it is a new thing a client can ask
- [x] A message that is no launch: decided with a measurement of what the bus library lets us see, either noted as a refusal for a start by the bus or written as a limit with its reason
- [x] Both outside readers on the serving file as landed, before merging

## Log

- 2026-12-22T23:28Z Read only (the kit coordinator's question, from T558's second review): the bus library gives a connection no way to see a method call that no served object takes.
  - rune-dbus at the pinned commit 03710ffd, server.rs, dispatch_method_call and invoke_method: Peer and Introspectable are answered inside the library, Properties too, and a call to a path or interface nobody serves is answered UnknownObject or UnknownInterface there; there is no fallback handler, message filter or count. A call with no interface header does reach every interface served at its path.
  - So seeing a no-launch message would take a patch to our fork (a hook, or a count of calls answered without a handler), or serving an object at the root path.
- 2026-12-23T00:22Z assigned: launch agent
- 2026-12-23T00:22Z started
- 2026-12-23T00:27Z Design sent to the kit coordinator (read from main a26397bb and rune-dbus 03710ffd); no code yet.
  - 1: a caller in our mount namespace with root / is read from /proc only; any other caller's root is read on a worker within 200 ms, at most 4 stuck.
  - 2: allowed callers remembered by unique name (bounded map, no watch); at most one question a second per unique name.
  - 3: the library cannot answer a call later (server.rs). Recommended: a small fork patch for deferred replies; an open judged past 20 ms is deferred, one at a time, a second answered Busy and retried by the launcher.
  - 4: a new call, com.rougeos.Launch.KeepRunning(), for kept apps only; same reach as a by-hand start of the unit.
  - 5: the library cannot show a ping. Proposed: an app that is not kept, started by the bus with no call, waits its quiet time unseen instead of opening a window.
  - Steps S1 (1, 2), S2 (4, 5), S3 (3), each with its checks.
- 2026-12-23T00:28Z The coordinator, 2026-12-23: the launch agent's design read and agreed, with one change. In three steps, each landing alone.
  - Step 1, nothing new for a client: a caller in our own root is recognized from /proc alone, with no read under the caller's root; any other caller's root is read on a bounded worker (200 ms), with a cap on reads stuck in the kernel, and the same cap for the judge's threads. Allowed callers are remembered by their unique bus name in a bounded map, with no watch on the bus; a caller refused without being remembered is asked about at most once a second.
  - Step 2: an app that is not kept, started by the bus with no call in 250 ms, serves its name for its quiet time with none of its code run, then ends; a late real launch is still taken. So a ping or an introspection no longer opens a window. A kept app's stub, at the end of its quiet time, goes on as a windowless start instead of ending.
  - Step 3: a reply answered later, as a small patch on our fork's bus library, so that an open judged slowly no longer holds an activate; one such open at a time, a second answered busy and retried by our launcher. Both outside readers read the serving file at this step's head before it lands.
  - The coordinator's change: the agent proposed a new call for a start with no window that meets a stub. Ruled out: it is one more thing any local process can ask, where the kept stub going on at its quiet time's end cures the same case with nothing added.
  - Kept as a written limit: the shared rate of 100 questions a second to the bus.
- 2026-12-23T00:28Z Design read by the kit coordinator (#3356): 1, 2, 3 (as the last step, a fork patch) and 5 as proposed; 4 changed: no new call; a kept app's stub goes on windowless at the end of its quiet time, counted from the first refused call.
  - Read: today the quiet time IS pushed back by each refused call (Shared::decided sets Refused(now)); S2 fixes it.
  - Branch kit/t584-serving-bounds from main; S1 begins.
- 2026-12-23T00:35Z S1 committed on kit/t584-serving-bounds (0a5b35dc5, [skip ci]); remote job 20261223-003500-057a started.
  - A caller in our mount namespace with root / is read from /proc alone; any other caller's root is looked under on a thread within 200 ms (ROOT_READ_WITHIN), refused com.rougeos.Launch.Stalled past it.
  - One count of stuck reads for the app (new kit_core::stuck): the judging of opens and the reads of roots together, cap 4.
  - Verdicts keep allowed callers (with their group), refused ones, and ones refused unread for 1 s; 256 each, the oldest forgotten; forgetting never allows.
  - Checks: launches.serving.* (ours-from-proc, not-dumpable, one-connection-flood, chroot, own-namespace, root-stalls, stuck-cap, stuck-come-back); kit-core unit cases.
- 2026-12-23T00:38Z S1 job 20261223-003500-057a at 0a5b35dc5: launches 82 PASS / 4 FAIL, kit-core 93/94.
  - Passed: serving.ours-from-proc, not-dumpable (UnknownCaller, in words), one-connection-flood (2 questions for 300 calls in 1.5 s; another caller's activate taken meanwhile), stuck-come-back.
  - Failed: chroot, own-namespace, root-stalls, stuck-cap: this container allows no user namespace (unshare EPERM), so the check's caller could not make a root of its own. One unit case used a file where a folder was meant.
  - Fixes (f1fd7ed6d): the decision is kit_core::launch::is_our_root, with its unit case; the check chroots as the container allows and reports a root the machine cannot make as UNJUDGED; a chroot holding /.flatpak-info is refused Sandboxed.
  - Job 20261223-003850-f038 started, with a probe of the container's user and rights.
- 2026-12-23T00:39Z The coordinator, 2026-12-23, from the agent's status on step 1: on the build machine 82 checks passed; the four that need a caller with a root of its own could not be made there (the container refuses a user namespace), so they are being reshaped and will print unjudged where the machine cannot make such a caller. The coordinator's rule: they are judged on at least one architecture of the hosted run before step 1 lands.
  - Confirmed by the agent in the code on main: each refused call pushed the quiet time back, so one client could keep a kept app's start waiting for good. Step 2 counts it from the first refused call.
- 2026-12-23T00:40Z Coordinator (#3373): the lines needing a caller with a root of its own must be judged on at least one hosted architecture before step 1 lands.
  - Done (87e85c65b): root-stalls, stuck-cap and stuck-come-back now use a checks' hook, KIT_TEST_FOREIGN_COMM (test-hooks only): a caller of that process name has its real root looked under as if not ours, so the bound and the stuck count are judged on any machine.
  - chroot, chroot-sandbox and own-namespace still need a real root; where the machine refuses, they are UNJUDGED and print what it lets a process make (uid, chroot, user and mount namespaces).
  - Stopped my queued job 20261223-003850-f038 (superseded by this commit); job 20261223-004018-a564 started.
- 2026-12-23T00:41Z Coordinator (#3375): chroot and chroot-sandbox must be judged on the hosted run; own-namespace may stay unjudged there, its real case to be judged in the image's test (the coordinator asks the base system's coordinator), and T584 stays open until it is.
  - opens.md says so as it stands today (eec17e652).
- 2026-12-23T00:53Z S1 job 20261223-004018-a564 at 87e85c65b: passed. kit-core 95/95; addon and typecheck OK; launches 84 PASS / 0 FAIL in 56 s.
  - serving.root-stalls (refused Stalled at 209–211 ms), stuck-cap (the fifth refused at once, and an open refused naming the earlier reads), stuck-come-back: PASS through the hook.
  - chroot, chroot-sandbox, own-namespace: UNJUDGED; this container runs as uid 501 with no capabilities (no chroot, no user or mount namespace).
  - Docs since: eec17e652 (what is checked where), 52fdaf642 (Files declares, present tense). Branch head 52fdaf642.
- 2026-12-23T01:21Z Real-root lines judged once in an OrbStack machine (rouge-de-ts, arm64, kernel 7.2.12), as the coordinator ruled (#3417, #3419): the hosted run's own test-hooks module (kit-bin-ARM64, run 51212780034), no hook set, the app as the person, callers given roots of their own through a root helper under sudo and dropped back.
  - chroot: root link the folder, looked under, taken. chroot-sandbox: looked under, Sandboxed.
  - own-namespace: ns link differs, root reads /, looked under, taken.
  - own-namespace-sandbox (pivot_root to a tmpfs whose /.flatpak-info only that namespace sees): root reads /, looked under, Sandboxed.
  - Removed afterwards: the 69 MB module, node_modules (164 MB), the bundle; the scripts' text sent to the coordinator (#3421).
- 2026-12-23T01:21Z The coordinator, 2026-12-23: step 1's hosted run 51212780034 (52fdaf642) read: green on arm64 and macOS, 0 FAIL; the serving lines pass (a stalled root refused at 201 ms each, the fifth stuck read refused at once, one connection's flood costing 2 questions). Its x86_64 half was started after.
  - No hosted runner can make a caller with a root of its own (no chroot, no namespace there), so the three lines that need one were unjudged on it, as on the build machine.
  - They were judged once on a real kernel instead, in a Linux machine with root on the development Mac (arm64), with the hosted run's own module and no test hook: a caller in a chroot is looked under and taken; a chroot holding the sandbox's file is refused Sandboxed; a caller in a mount namespace of its own, whose root reads '/', is looked under and taken; and the same with the sandbox's file visible in its namespace only (the case the two-link rule exists for) is refused Sandboxed. Four of four, the app's own trace saying 'looked' for each.
  - The real Flatpak case stays the image's (T591).
- 2026-12-23T01:36Z The coordinator, 2026-12-23: step 1's second hosted run (51216665544, for the x86_64 half) failed on arm64 before x86_64 started, on two lines of the power check that count wakeups in an app at rest: 2 wakeups each, both in the JavaScript engine's own threads. Not this branch's: the same check failed the sound follow-up's run earlier tonight, and its fix is on that branch. Order now: the sound follow-up lands first, main is merged into this branch, one run with both architectures.
- 2026-12-23T01:55Z Main (ed7230fc, with the power check's fix) merged into the branch: head 327376c4b, [skip ci]; the coordinator starts the run on both architectures.
- 2026-12-23T02:36Z The coordinator, 2026-12-23: step 1 landed on main as aaa818af (one signed commit, 9 files), on hosted run 51222974688 read by the coordinator: both architectures and macOS green, 0 FAIL, the serving lines passing (ours-from-proc, not-dumpable, one-connection-flood, root-stalls at 201 ms, stuck-cap, stuck-come-back).
  - The three lines that need a caller with a root of its own stay unjudged on hosted runners, which let no process make one; they were judged once in a Linux machine with root on the development Mac, four of four.
  - Step 2 goes on; the OS and apps coordinators are told.
- 2026-12-23T02:37Z S2 committed (d6a16047c, after merging main with step 1 landed as aaa818af): the quiet time from the first refused call; a kept app's waiting start goes on windowless at its end; a start with no call for an app that is not kept opens nothing and waits the same; changes.md and opens.md say it, with the step 1 New line.
  - Checks: from-bus.no-call-opens-nothing, no-call-then-taken, no-launch.{by-hand,ping,introspect,properties}, quiet-from-first, kept-stub-goes-on.
  - Remote job 20261223-023744-36b0 started.
- 2026-12-23T02:40Z S2 job 20261223-023744-36b0 at d6a16047c: 88 PASS / 3 FAIL, kit-core 95/95; all three failures the checks' own.
  - no-call-opens-nothing read an evaluated note of an earlier start of the same app.
  - from-bus.refused and quiet-end read the starts and statuses that the new no-launch checks had left on the same app.
  - The new behaviour passed: no-launch by hand, ping, introspect, properties (NoCall, status 0 at about 2.3 s); quiet-from-first (2045 ms with two refused); kept-stub-goes-on; no-call-then-taken.
  - Fixed (ac1a9cd7c): an app of their own for the no-launch checks; only new notes counted. Job 20261223-024038-fbce started.
- 2026-12-23T02:42Z S2 job 20261223-024038-fbce at ac1a9cd7c: passed. kit-core 95/95; addon and typecheck OK; launches 91 PASS / 0 FAIL / 3 UNJUDGED (the real-root lines, as agreed) in 71 s.
  - ci.md's launches time updated (41baf51b3, docs only). Head 41baf51b3, ready for the hosted run.
- 2026-12-23T03:21Z The coordinator, 2026-12-23: step 2 landed on main as 310bd8ab (one signed commit, 5 files), on hosted run 51230700509 read by the coordinator: both architectures and macOS green, 0 FAIL, no failed stage.
  - A start by the bus counts its quiet time from the first refused call; a kept app goes on with no window at its end; an app that is not kept and was started with no launch opens nothing and ends (about 2.3 s in the checks, status 0).
  - Step 3, the deferred reply, goes on; the OS and apps coordinators are told of the visible change.
- 2026-12-23T03:23Z Step 2 is on main as 310bd8ab (coordinator, hosted run 51230700509).
  - Step 3 begun: the deferred-reply patch for the fork, written against the pin 03710ffd, to come under kit/patches/rune/proposed/.
- 2026-12-23T03:29Z Step 3: the fork patch for a deferred reply is written, kit/patches/rune/proposed/dbus-deferred-reply.patch (4c61b6133), with its note in the patches' README.
  - Sent to the coordinator to read; asked how the fork commit and the pin are sequenced, and where the dropped-reply case is proven.
  - Main merged into the branch (358906954), a conflict in kit/docs/changes.md resolved by keeping both entries.
- 2026-12-23T03:31Z Coordinator (#3513): a check-only job for the patch first, then the fork commit; no unit case in the renderer's suite, the kit checks are the proof.
  - The patch is now on the fork's b6b84cf9 (pin-2026-12-23a), without the unit case (456a1a82d).
  - Remote job 20261223-033133-c21f: the fork exported at b6b84cf9 under the slot's build/t584, the patch applied, cargo check of rune-dbus (its own lock) and of kit-backend-rune and kit-node-host with the fork's crates by path; its own target folder, removed at the end.
- 2026-12-23T03:38Z Check-only job 20261223-033743-61f0 passed: the patch applies cleanly on b6b84cf9; rune-dbus checks (1.6 s); kit-backend-rune and kit-node-host check against the patched fork by path (27.5 s). 43 s in all, 697 MB peak under build/t584, removed.
  - Two earlier runs were setup faults of the job script (033133-c21f, 033549-93ae), not of the patch.
  - Sent to the coordinator to read and push to the fork.
- 2026-12-23T03:39Z The coordinator, 2026-12-23: step 3's patch for the renderer fork (a bus call answered later, from another thread; a reply dropped unsent answers Failed) read whole and accepted as written; on the fork as c1ac1d45, tag pin-2026-12-23b, on top of the blur's opaque-region commit.
  - The agent's check-only job first showed it compiles against the fork with the backend (43 s, everything it wrote removed).
  - The unit case was taken out of the patch: the renderer's own suite is never compiled or run by us, so the proof is on our side (a deferred open answered at closing, a judging thread that panics or ends early answering Failed).
  - Next: the branch's pin moves to it, the kit side is pushed and checked on the build machine; the serving file at that head goes to both outside readers before it lands.
- 2026-12-23T03:40Z The coordinator read the patch and pushed it to the fork: c1ac1d45 (pin-2026-12-23b), on b6b84cf9.
  - The branch's pin is moved there (kit/Cargo.toml, kit/Cargo.lock), the patch out of proposed/ with its rows in the patches' README.
  - The kit side is pushed, d925eca51 ([skip ci]): an open judged inline for 20 ms at most, then its reply deferred to a thread of its own; one at a time, a second slow one answered Busy, which kit-react start sends again every 100 ms within 12 s; closing answers a pending open Ending; a dropped reply answered Failed.
  - Found and fixed: in a start by the bus whose first call is a slow open, a call taken meanwhile is now the start's first launch.
  - 7 new checks (launches.serving.slow-open-activate, second-slow-open-busy, busy-sent-again, deferred-at-closing, deferred-panic, deferred-early; launches.from-bus.slow-first-open-then-activate), 2 hooks (KIT_TEST_SLOW_STAT_MS, KIT_TEST_DEFERRED_ENDS).
  - Remote job 20261223-034027-e77d started.
- 2026-12-23T03:42Z A fault in my first kit side, found by reading it before its job ended: a Busy answer let a judging go, counted among the stuck, so a launcher sending its open again every 100 ms would fill the cap of 4 with its own retries within half a second, and its open would then be refused Stalled.
  - Changed (not pushed yet): while an open is judged off the serving thread, another open is answered Busy before any judging begins, so a retry costs no thread; the launcher sends again every 250 ms (4 a second, under the per-caller rate of 10).
  - The cost, written in opens.md: while one open waits on a slow folder, another open waits too, even one on a disk that answers, for up to 10 s.
- 2026-12-23T03:45Z Remote job 20261223-034027-e77d at d925eca51 (the new pin, --locked): checks clean, kit-core 97 of 97, module built with the hooks, typecheck and the hooks test pass; launches 94 pass, 2 fail, 3 unjudged (the real-root lines), 88 s.
  - FAIL busy-sent-again: the fault logged above, seen as predicted (4 retries, then Stalled); fixed in c2ed52101.
  - FAIL slow-open-activate: the check read the launches before the app had written the activate's; it now waits for it.
  - The deferred-at-closing (Ending 8 ms after quit), deferred-panic and deferred-early (Failed in 31 and 27 ms) and the from-bus slow first open pass.
  - Job 20261223-034546-1bc5 at c2ed52101 started.
- 2026-12-23T03:51Z Remote job 20261223-034546-1bc5 at c2ed52101 passed: checks clean with --locked at the new pin, kit-core 97 of 97, module with hooks, typecheck, hooks test; launches 98 pass, 0 fail, 3 unjudged (the real-root lines), 85 s.
  - slow-open-activate: activate answered in 2 ms while the open waited; the open answered at 1511 ms.
  - second-slow-open-busy: Busy in 3 ms. busy-sent-again: the launcher's open taken after its retries, two judgings off the thread in all.
  - deferred-at-closing: Ending 4 ms after quit. deferred-panic and deferred-early: Failed in 38 and 31 ms, the app still serving.
  - The head is 5fb5b4a53 (the CI notes' time, docs only, [skip ci]); sent to the coordinator as stable for the outside readers.
- 2026-12-23T03:53Z The coordinator, 2026-12-23, step 3 at the branch's head 5fb5b4a5 (the renderer pin at the fork's deferred-reply commit).
  - The agent's remote job passed: the launches part 98 passes, 0 failures, 3 not judged (the real-root lines that machine cannot make), seven new checks among them.
  - Two changes from the agreed design, both accepted: Busy is answered before any judging while one open is pending (a retry must cost no thread: the first job showed retries filling the stuck cap); and a call taken while a start's first open is deferred counts as that start's first launch.
  - A limit the coordinator accepts and has asked to be written: a caller that keeps sending slow opens can hold the one slot most of the time, so that other callers' opens are answered Busy until the launcher gives up after 12 s. It is the same person's process.
  - Both outside readers are reading the four serving files at that head, with the agent's list of bounds as the claims to check. Nothing lands before their findings are ruled on and a hosted run is read.
- 2026-12-23T03:53Z Coordinator (#3556): both changes accepted (Busy before any judging while an open is pending; a call taken during a deferred first open is the start's first launch). Both outside readers are reading the serving files at 5fb5b4a5.
  - The limit the coordinator asked to be written (a caller that keeps sending slow opens can hold the one slot, others get Busy until the launcher's 12 s run out) is in opens.md, committed locally as 2f951358e and not pushed: nothing is pushed until the readers' findings and the coordinator's ruling.
- 2026-12-23T03:54Z The first outside reader's answer, read by the coordinator, 2026-12-23.
  - It declined the part of the reading about what a caller can make the app hold, and gave a correctness reading only. It is not asked again in other words.
  - What it confirmed in the code: the verdict tables' caps, the shared question rate, the body's bound before decoding, the inline wait, the stuck count's pairing of count and uncount under one lock.
  - Three faults of the text, to verify: the design still says somewhere that a start's quiet time runs from the last refused call (the code keeps the first); it describes a start by hand that ends as an activate (the code's not-kept branch waits as a refused start does); and the panic checks cover the answering thread, while a panicking judging thread is answered Stalled, not Failed.
  - The second outside reader is still reading. For the part the first declined, a fresh reviewer of ours reads the same four files with the same questions.
- 2026-12-23T04:00Z The second outside reader's answer, read by the coordinator, 2026-12-23: merge after named fixes. Two of its findings checked in the code by the coordinator and real.
  - A launch delivered, answered Ok and then dropped: a valid call that arrives while a start's first open is judged is not counted as the start's first launch if that open is then refused, and the start ends after its quiet time.
  - A window nobody asked for: an app that is not kept, started by the bus, whose connection is lost in the first quarter second, opens a window; later than that it ends cleanly.
  - Also to fix: a call can revive a start whose quiet time is over; two locks are held across a send on the connection; a Busy open's paths are decoded before the Busy answer, and an open's count and lengths are checked only inside the judging thread.
  - Faults of the text: two stale bullets, three comments, the stuck count's wording.
  - Accepted as limits: the stuck cap filled by callers whose own root hangs, and the slot held by slow opens.
  - Sent to the agent as five fixes, each with a check. A fresh reviewer of ours is still reading the part the first reader declined.
- 2026-12-23T04:02Z Step 3: the readers' findings and the coordinator's ruling received (#3558).
  - Five MUST FIX items (the first-call machine, a window nobody asked for, an expired quiet time revived, locks across a send, a Busy open read), three small, six of text.
  - Fixing them now, each with a check that fails before and passes after.
- 2026-12-23T04:02Z A fresh reviewer of ours read the same four files, 2026-12-23: merge after named fixes. It found the lost launch independently, in two forms, and the same lock held across a send; no fault beyond the second outside reader's.
  - Added to the agent's list: the stuck count can pass 4 by one (a place reserved at the start would make the number true), a panicking judging thread is answered Stalled with a false text, and five places where the text does not match the code.
- 2026-12-23T04:16Z Step 3, the review's fixes written and pushed (#3558, #3559).
  - 1c979754b: the checks and the checks' hooks alone, on the code as it was, to show each check failing before.
  - 1506b6c6d: the fixes. A launch given under the gate is the start's first whatever the order: the gate carries a mark, read under first then the gate as the end is decided, and a launch taken moves a refused state to taken.
  - No start of an app that is not kept opens a window without a call; a call once the quiet time is over is answered Ending; no reply is sent or dropped under a lock.
  - Busy before decoding, an open's bounds before its judging; each read holds a place in the count from its beginning, so it never passes four; a judging that panics is answered Failed.
  - One remote job runs both: the new checks on 1c979754b, then all of the launches part on 1506b6c6d at 2 and 4 processors.
- 2026-12-23T04:19Z Waiting: the review job (20261223-041608-a460) is queued behind other kit jobs on the remote build machine.
- 2026-12-23T04:37Z Step 3's review fixed, head 3342dd729 (pushed).
  - Remote job 20261223-041608-a460: on 1c979754b (checks alone) every new check failed; on 1506b6c6d the launches part was 106 PASS, 0 FAIL, 3 UNJUDGED at 2 processors (94 s) and at 4 (93 s); kit-core 98/98.
  - Reported to the kit coordinator, item by item; waiting for its ruling and the hosted run.
- 2026-12-23T04:39Z From the OS coordinator, 2026-12-23 (its T591; base run on the image at the pin of aaa818af, x86_64, a real session): a sandboxed app that calls Files' Activate is refused with the launch error, with Files running and with Files not running; no window appears; Files' journal names the caller by its scope; the session's own Activate then opens one window.
  - Not covered there: the portal's sub-sandboxes and aarch64 (a first reading is started).
  - Step 3, the review's five items fixed at 3342dd72 with checks that failed on the code as it was (the agent's remote job: launches 106 pass, 0 fail, 3 unjudged at 2 and at 4 CPUs). The full hosted run is started; a fresh reviewer reads the fixed code whole, not told what was fixed.
- 2026-12-23T04:51Z A fresh reviewer read the fixed code whole (bus.rs and stuck.rs at 3342dd72), not told what was fixed: nothing serious. No launch lost, doubled or given past the gate; no lock-order inversion; the count of reads cannot pass its cap or leak; each new check traced as failing on the code before its fix.
  - To fix in one more commit set: a panic in our own delivery under the gate drops the reply with the gate held and poisons it (a caller cannot cause it); whether a deferred reply keeps the app's name owned after the serving thread panicked; four places where the text says more than the code does; two checks to make stricter.
  - Accepted by the coordinator as a limit, to be written plainly: a session process with a mount that never answers can fill the four reads for as long as the mount hangs, and opens of files in that app from elsewhere are then refused until it answers; the app, its windows and its plain launch go on. A sandboxed caller never reaches this path.
  - No further review round: the coordinator reads the last diff itself, then one hosted run.
- 2026-12-23T05:01Z Step 3, the last review's items 1 to 6 written: ccc3aed9e on kit/t584-serving-bounds [skip ci], the changes.md entry kept local on top.
  - A reply taken out before the gate's guard (take_and_give), and the three locks taken poisoned or not (held), with a unit case of a deliver that panics.
  - The serving thread's guard closes the connection, and after a panic shuts the gate and answers the pending open Ending: the reply's clone of the connection (one socket behind an Arc in the bus library) no longer keeps the name.
  - A kept app's call after its quiet time is decided under the same lock: an ordinary launch.
  - The texts: opens.md, bus.rs, stuck.rs as the code does; the second way to fill the count written as accepted.
  - Checks: no-reply-under-lock UNJUDGED without the watch; kept-gone-early, kept-gone-after-a-call, late-call-kept, serving.panic-while-deferred.
  - The hosted run 51248683862 failed quiet-end at 1999 ms against 2000: its not-less is now counted from the call's send.
  - Remote job 20261223-050124-2501 validates it.
- 2026-12-23T05:02Z Hosted run 51248683862 on 3342dd72 failed on one line (arm64; the rest skipped after it): launches.from-bus.quiet-end, 1,999 ms seen against a quiet time of 2,000 ms.
  - The coordinator's reading: the app ended as it should; the line compares two clocks of different origins at the edge. The agent confirms by evidence (what the line measured in earlier green runs) before the line is changed, and no bound is loosened without its argument written beside it.
  - It joins the commit set that answers the fresh review; the next run is the one to land on.
- 2026-12-23T05:15Z The coordinator read the last commit set itself (3342dd72 to a0cc4377: bus.rs whole diff, stuck.rs, the checks):
  - a reply is now taken out and the launch given in one function whose order makes the gate free before the reply can be dropped, a panic included, with a unit case; a poisoned lock is taken all the same, with the reason written;
  - the serving thread's end closes the connection on every way out, so a panic no longer leaves the name owned while a deferred open is pending (new check: answered Ending and the name let go within 1.5 s);
  - a kept app's late call is an ordinary launch, decided under the same lock as the time (new check);
  - quiet-end is judged on the app's own clock, and what a person waits has its own line with argued bounds; the lock watch says UNJUDGED when no build watched.
  - Found sound. Hosted run started on a0cc4377 as overflow while the build machine's queue is five deep; it is the run to land on.
- 2026-12-23T05:41Z Build machine job 20261223-050825-4925 on a0cc43775 passed: 10 PASS, 0 FAIL, 3 UNJUDGED (chroot lines, no root on the machine).
- 2026-12-23T06:01Z Hosted run 51254391661 on a0cc43775 passed, every job green on arm64 and x86_64 (macos included).
- 2026-12-23T06:01Z Step 3's hosted run read by the coordinator: kit run 51254391661 on a0cc4377, success on both architectures and macOS.
  - 111 launches lines pass on each architecture; 0 FAIL, 0 tracebacks, no failed stage in any job.
  - Unjudged, as expected: the three lines that need a caller with a root of its own (hosted runners let no process make one), and on x86_64 the parts under our compositor.
  - Not landed yet: main has moved 110 commits since the branch last merged it, with five files in common (the backend's Cargo.toml, the patches' README, a CLI test, two docs). The branch is merged with main, and with the blur's app half since both move the renderer's pin, and that tree gets its own run before the landing.
- 2026-12-23T06:03Z Merged main and the blur's head 04c6f4259 for the joint landing; pushed 013ffd6e1 [skip ci]: pin kept c1ac1d45 (every lock and manifest hunk differed only by the rev), changes.md keeps every entry, the final wording on top.
- 2026-12-23T06:04Z Train merge for the joint run: pushed 723de628c [skip ci] with main b84653c30, t530 04c6f4259, t535 e95c9296f, t596 5aac5949c; one conflict, changes.md, entries kept in landing order; pin c1ac1d45.
- 2026-12-23T06:05Z The landing goes as a train of four, on one hosted run of the tree main will end at: kit/t584-serving-bounds at 723de628 holds main (b84653c3), the blur's app half (04c6f425), menus built in (e95c9296), the input tool's fix (5aac5949) and launch serving's step 3, with the renderer pinned at c1ac1d45 everywhere. The coordinator checked that it contains the four heads and main, and started the run at 06:08Z. When it is read green the four land as one squash each, in that order, and main's kit tree is compared with the run's.
- 2026-12-23T06:55Z On main, 2026-12-23, after run 51262188453, read by the coordinator on both architectures and macOS; main's code equals the tree it judged.
- 2026-12-23T08:35Z No work is left here on the agent's side: all of it is on main (074ec8af), which is why the task went quiet. It waits for the coordinator to go through the Done when items and close it.
  - Where to read each: callers remembered, kit_core::launch::Verdicts; the slow open, opens.md, "A running app"; the start with no window and a message that is no launch, opens.md, "An app the bus starts: option C".
- 2026-12-23T08:35Z checked: The caller's read is bounded off the serving thread; a caller that was allowed is remembered by its unique name and costs no question again; a check for each
- 2026-12-23T08:35Z checked: A slow open does not hold an activate past its bound: the design chosen and written first (judging off the serving thread, or one open in flight with the rest refused at once)
- 2026-12-23T08:35Z checked: A start with no window reaches a process that holds the name without the app's code, and is sent again when that process is ending: the call it uses named with its licence to exist, since it is a new thing a client can ask
- 2026-12-23T08:35Z checked: A message that is no launch: decided with a measurement of what the bus library lets us see, either noted as a refusal for a start by the bus or written as a limit with its reason
- 2026-12-23T08:35Z checked: Both outside readers on the serving file as landed, before merging
- 2026-12-23T08:35Z done

## Result

One misbehaving program of the person's can no longer keep an app's launches from being served. Each way found has a bound, and a check.

- A flood of calls from one connection costs that connection only.
- A slow disk behind an Open no longer holds up an activate: answered in 2 to 10 ms meanwhile.
- A start that meets a process not running the app's code goes on by itself. This needed no new call that any program could send.
- A message that is no launch opens nothing.

Both outside readers read the serving code before it landed, and their findings were fixed (run 51254391661, then 51262188453 on the landed tree).

One accepted limit is written down: a caller that keeps sending slow Opens can hold the one slot for them, and others are told busy for up to 12 s.

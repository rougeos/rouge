---
id: T1873
title: Apps — Retire leftover waits after delegated checks finish
status: done
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T23:22Z
parent: T118
---

## Goal

Check which background jobs still serve current work when memory pressure delays a check. Coordinate with the other areas. Keep the area and design subscriptions live. Do not change anyone’s editor, virtual machine, user sessions or account data.

## Done when

- [x] Identify repeated work and distinguish active watches from finished assignments. Measure the cost and the change after retiring unneeded Apps waits.
- [x] Verify the two area subscriptions and the current task listeners. Report larger opportunities privately with their effects.

## Log

- 2026-12-27T00:40Z started
- 2026-12-27T00:40Z Requested an inventory from all five other area coordinators. The largest group of project waits was the task listeners. A sleeping Git process was a file system monitor. I am separating completed assignments from the current area and design watches.
- 2026-12-27T00:45Z I retired 25 task and 97 message listeners left over from Apps assignments. I checked the task, process and active subscriptions before stopping each group. Only the coordinator and backup subscription pairs remain in this session.
- 2026-12-27T00:45Z All five other coordinators replied. Across the machine, the task and message listeners’ combined footprint fell from about 4.3 GiB to 2.8 GiB during the cleanup. That includes work by other areas. The figure includes compressed memory.
- 2026-12-27T00:45Z checked: Identify repeated work and distinguish active watches from finished assignments. Measure the cost and the change after retiring unneeded Apps waits.
- 2026-12-27T00:45Z checked: Verify the two area subscriptions and the current task listeners. Report larger opportunities privately with their effects.
- 2026-12-27T00:45Z done
- 2026-12-27T03:13Z In a later check I found three more old mailbox waits inside restarting shells for T496, T497 and T797. The design agents had stopped and all three threads were covered by the primary and backup watches. I verified the jobs had empty queues and retired those three pairs. They held 8.6 MiB resident in total. Both coordinator subscriptions remained active.
- 2026-12-27T03:47Z The OS coordinator retired a test stand-in that was still polling 31 hours after its worktree disappeared, and two build-machine waits matching their own commands for over two hours. I confirmed all three exited and both clients disappeared.
  - Across areas, the original 4.3 GiB of task and message listeners now measures about 2.1 GiB. The remaining older task watches can pick up the lighter reader on their next wake. The area and preview watches remain active.
- 2026-12-27T04:08Z A local kernel link overlapped a native Kit build. The system wrote another 2.6 GiB to swap between 03:53 and 04:08 UTC, with both workloads advancing. The Mac coordinator will use remote builds for future rebuilds. The Kit agent will hold new builds while pressure is elevated. Apps is deferring local drawings.
- 2026-12-27T04:15Z The complete spike from 03:53 to 04:11 UTC wrote 5.1 GiB to swap. The kernel and native build both finished. A brief later link also finished. Pressure returned to normal and the swap-out count stayed flat through 04:15 UTC.
  - The last comparable measurement of listener footprint across areas fell from 4.3 GiB to 2.1 GiB. Kit’s watches later stopped together. I asked for confirmation and excluded that extra drop. Apps has retired 125 redundant waits in total, with both pairs of area watches still active.
- 2026-12-27T04:17Z The flat interval ended between the 04:14:54 and 04:15:16 UTC readings. A further 0.49 GiB was written to swap. At 04:16:58 memory pressure was still normal and swap in use was down to 10.4 GiB. No additional stall found.
- 2026-12-27T04:22Z Kit’s area listeners are back. A local graphics module build unexpectedly recompiled a dependency outside the shared lock. The compiler reached 6.9 GiB and the machine briefly returned to warning. The command ended on its own. The Mac coordinator confirmed kernel and module builds will move off this machine.
- 2026-12-27T04:38Z The compositor compiler and account tests finished. The virtual machine’s measured footprint fell from 9.0 to 5.5 GiB. The swap-out count held steady from 04:23 to 04:38 UTC while pressure still showed a warning.
  - The next two local jobs are in the build queue. Its first job waits up to five minutes for memory pressure to clear. The second waits for the first to enter a slot. Neither wait needs stopping.
- 2026-12-27T04:48Z After 864 MiB of additional swap writes, I asked OS to keep heavy jobs from starting alongside each other when pressure persists. OS changed the shared queue at 04:48 UTC. After five minutes of warning a heavy job now waits for an empty queue of running jobs or for normal pressure.
  - OS checked continued pressure, normal pressure and recovery on a copy. I checked the installed script and shell syntax. Jobs already running were left alone.
- 2026-12-27T05:22Z Found a Git log waiting 41 minutes for its pager in T1949. The Mac coordinator ended that pager. I confirmed that the pager, the Git command and the host client all exited. They held little memory. The larger compiler and test VM were progressing. Apps deferred a repeat check during the warning, then ran it at normal pressure.
- 2026-12-27T05:23Z The Mac reached warning twice during consecutive compiles alongside a test VM with about 2.2 GiB resident. The swap-out count held steady. Pressure returned to normal after the second compile. Asked OS to include the VM in the shared queue for future runs.
- 2026-12-27T05:28Z OS confirmed that the running VM started outside the shared queue. Further runs will use the heavy queue with a 30-minute limit. Memory pressure was normal and the swap-out count remained unchanged at 05:27 UTC.
- 2026-12-27T05:57Z The later disk image build and compositor check briefly overlapped. They finished normally after about 4.8 GiB of additional swap writes. Pressure returned to normal and the swap-out count held steady through 05:57 UTC.
  - The next OS packaging job uses the shared queue. The new Files preview reused the matching module. No further stuck process found.
- 2026-12-27T06:08Z At 06:04 UTC the 38 task and message listeners across areas used about 603 MiB combined. At 06:08 UTC 36 used about 580 MiB. The original reading was 4.3 GiB. Active assignments also changed, so only part of the drop can be attributed to cleanup.
  - Both Apps watches were active, pressure was normal and the swap-out counter held steady across the two readings. No additional stalled job identified.
- 2026-12-27T06:42Z At 06:38 UTC two jobs in the shared queue overlapped. The Mac had been at normal pressure when image packaging started alongside compositor tests. The warning followed, with 6.05 GiB of swap writes by 06:39:55. The VM’s measured host footprint reached 26.5 GiB. Apps paused both local replays.
  - Both jobs advanced. The Mac coordinator agreed to run the next image unpack and seal alone and measure before and after. The separate cost of each job remains unknown.
- 2026-12-27T06:44Z Kit identified the other job as its desktop build. Kit will send future builds tonight to hosted machines. The image packaging was the Mac job. The OS tests began later. Total swap writes increased by 6.77 GiB between 06:38:50 and 06:41:45 UTC and held steady through 06:44:29.
  - I verified the OS proposal in 70ff92067. It gives the local disk build a 6 GiB soft memory threshold. OS will compare the next two builds with and without it. This change has yet to be measured.
- 2026-12-27T06:50Z I checked the OS coordinator’s 44 readings of an image unpack without the new threshold. From 06:45:04 to 06:45:35 UTC swap use rose by 3,489 MiB. Guest file cache reached 16,767 MiB. The guest still reported about 17 GiB available. Six samples showed a host warning.
  - The warning cleared before the job ended. By 06:50 UTC the VM helper’s footprint was 4.0 GiB. The 42 shared listeners used about 650 MiB. No stalled job found. Compare the next real unpack with the soft threshold.
- 2026-12-27T06:52Z Two finished Kit jobs appeared live at 06:51 UTC because their recorded process numbers were in use again. One belonged to an active Kit listener, the other to a different program. Neither old job occupied memory. I verified the programs and listener names, left both running and alerted Kit.
  - A listener entry alone is insufficient evidence for cleanup. All four current Apps subscriptions matched their programs and names.
- 2026-12-27T07:07Z A Files trial stopped before starting at the host’s warning level at 07:04 UTC. By 07:04:48 swap writes had increased by 2.83 GiB since 06:58. Pressure was normal again and writes held steady through 07:06:41. The trial then passed.
  - OS identified an older test disk builder for T1980. I found no 6 GiB threshold in effect. OS will use the updated builder on its remaining branches before unpacking the next image. The comparison with the threshold remains pending.
- 2026-12-27T07:13Z At 07:12 UTC 38 shared listeners used about 609 MiB combined, including compressed memory. Both Apps subscription pairs were listening. The running virtual machine shared its parent with an active test in the heavy queue. Pressure was normal. No further cleanup indicated.
- 2026-12-27T07:16Z At 07:13 UTC the first virtual machine lost its parent when T1980 ran again. The new job had another overlay and firmware file under the same names. The old machine retained 2,379 MiB, mostly compressed. I sent the file and process checks to OS for confirmation before it stops anything.
  - The Mac file event service used about one core and 4.2 GiB through 07:16 UTC. I am checking whether it subsides when the short-lived clients leave. The operating system owns that service.
- 2026-12-27T07:20Z OS confirmed the first T1980 machine was abandoned and stopped it. I verified both processes had gone by 07:17 UTC. The second ended on its own. OS asked that repeated tests stop the earlier machine first.
  - At 07:19 the host was at normal pressure. The file event service was still using a core. The count of new clients without a bundle identifier fell from 1,079 in five minutes to zero during a later 45 seconds. This does not establish a cause. I asked OS and Kit about file watches.
- 2026-12-27T07:22Z Kit identified a short round of local tests that follow file changes. These had finished before the file event service settled. OS reported no local file subscriptions from its tests. Kit will avoid overlapping its checks with heavy jobs.
  - Spotlight returned over 105,000 Rust files under the build folder. Excluding that folder is a possibility. No setting changed and the effect is unknown. By 07:22 UTC the file event service was down to 1.3 percent CPU with a footprint of about 4.3 GiB. Pressure was normal and the swap-out count had held steady for nine minutes.
- 2026-12-27T07:30Z Between 07:23:00 and 07:27:51 UTC the host wrote 489,023 more 16 KiB pages to swap, about 7.46 GiB. Swap in use rose by 2,389 MiB. Pressure was normal again at the second reading.
  - OS confirmed T1759 unpacked two images without a threshold while a 6 GiB test VM started. Mac reported no local image work. OS is limiting the T1759 work to one unpack at a time under a 6 GiB soft threshold. Its effect remains unmeasured.
- 2026-12-27T07:47Z A five-minute Spotlight query returned 7,520 recently created entries under the build folder. A single new Files worktree accounted for 7,373. The Mac indexers reached 423 percent CPU during that interval. The sample cannot attribute all of their work to this checkout.
  - In a disposable linked checkout of d99b044b4 I asked Git for just Files and the local tools. It wrote 155 of 6,853 tracked files. After staging the T1895 change only those two files differed and all paths remained in the tree.
  - I shared the commands with the other five coordinators. This reduces the number of files created for a narrow hosted check. No indexing preference or live checkout changed. The effect on memory is unmeasured.
- 2026-12-27T08:08Z From 08:04:53 to 08:07:41 UTC the Mac wrote 332,140 more 16 KiB pages to swap, about 5.07 GiB. Pressure reached warning then returned to normal. At 08:08:22 the file event service held 2.34 GiB resident. I left that system service alone.
  - OS confirmed the account tests were advancing and no OS image unpack ran then. The root test fell from a 3.09 GiB peak to 32 MiB. Its whole session peaked at 6.43 GiB. At 08:08:22 the shared Linux VM had 2.7 GiB used and 8.4 GiB in buffers and cache. The host helper had 9.86 GiB resident and fell to 3.07 GiB eight seconds later. This does not identify a single cause. Asked OS about a measured soft limit for large tests.
- 2026-12-27T08:10Z OS agreed to apply a 6 GiB soft threshold to the next root tests for T1813, T178 and T898. Its effect has yet to be measured. The swap-out count stayed flat from 08:07:41 to 08:09:57 UTC. Both Apps subscriptions and both backup subscriptions were active.
- 2026-12-27T08:11Z Between 08:09:57 and 08:10:51 UTC the Mac wrote another 1.95 GiB to swap. At 08:11:35 the swap-out counter was unchanged and pressure was normal. The agreed threshold applies to future tests.
- 2026-12-27T08:12Z Two Mac memory snapshots ten seconds apart at 08:12 UTC agreed. Twenty task listeners used 612 MiB in total and 23 message listeners about 36 MiB, measured with top’s MEM column. Both pairs of Apps subscriptions were active. The total is down from 4.3 GiB at the first check, including changes in active work across all areas.
- 2026-12-27T08:22Z OS found a 26-minute stall in T178. Both locks now reject a missing flock immediately. The restarted test made progress. Its group and both ancestors showed no memory threshold even though one had been requested. The session peaked at 6.42 GiB.
  - The host wrote 7.48 GiB to swap between 08:13:01 and 08:19:45 UTC, with a warning at 08:18. Several jobs overlapped. This does not identify one source.
  - OS confirmed that switching to root had started a separate session. I read the new launcher. It applies MemoryHigh to the session and reports its peak. OS tested it through two switches to root and a timeout. The next large test will show its effect under load.
- 2026-12-27T08:24Z The Mac wrote 6.1 GiB to swap in 52 seconds from 08:22:21 UTC. At the warning the Linux VM helper accounted for 22 GiB in top, including 20 GiB compressed. A native build, an OS test and a virtual machine were running. I asked Kit and OS to separate large jobs when possible.
  - I flagged the idle T1980 guest to OS. It held 1.7 GiB, mostly compressed. I confirmed it had exited by 08:24:31. Pressure was normal. At 08:24:39 the Linux helper measured about 9 GiB. The effect of the new session threshold on a full run remains unmeasured.
- 2026-12-27T08:25Z Timing correction to the preceding entry. The first 52 seconds accounted for 5.93 GiB. The full minute to 08:23:21 accounted for 6.13 GiB. The host wrote no further pages to swap between 08:24:08 and 08:25:03.
- 2026-12-27T08:40Z I read the two image build samples with OS and Mac. With the 6 GiB soft threshold, the measured group peaked at 6,149 MiB. The host helper still reached 16,070 MiB resident and 26 of 46 readings showed warning pressure. Its resident size fell to 3,451 MiB by the last reading.
  - Peak swap use rose 2,441 MiB over the starting level. The host wrote 3.52 GiB to swap between 08:37:17 and 08:38:47 UTC, during sealing and installation. The earlier run only unpacked an image. These runs cannot tell us how much the threshold helped.
  - OS will compare the same workload on a quiet machine in the performance review. Keep full image work separate from native builds. Both pairs of Apps watches are still running.
- 2026-12-27T08:57Z At 08:54 UTC, 19 board listeners used 573 MiB and 21 message listeners about 33 MiB across all areas. The swap-out count held steady from 08:54:19 to 08:57:01. Both pairs of Apps watches were live.
  - The Mac file event service held about 4.6 GiB resident. Spotlight returned 275 new entries under the build folder in five minutes. This count cannot identify the source of the load. I left system services running.
- 2026-12-27T08:59Z The T178 test log stopped for 6 minutes 41 seconds. OS confirmed a writer kept making small files after the body of the test had ended. Its guest process used about 11 MiB resident in my sample. OS stopped the stalled test. The suite continued and ended at 08:59:46 UTC with failures.
  - I confirmed the guest process and host client both exited. OS owns the test fix and individual time limits. The host swap-out counter had stayed flat since 08:54:19. The evidence does not link the stalled writer to the earlier memory spikes.
- 2026-12-27T09:12Z At 09:10 UTC, 20 board listeners and 23 message listeners used about 631 MiB together. Both Apps pairs were live. The Mac swap-out counter stayed flat from 08:54:19 to 09:10:10 and then rose by 2.18 GiB through 09:11:11.
  - During the T178 refused shrink test the virtual machine helper rose from 1.33 to 8.43 GiB resident in five seconds. The Mac reported warning pressure at 09:11:06. The suite was advancing. OS has the times for its memory review. Other work overlapped this measurement.
- 2026-12-27T09:12Z Found a separate build waiting for a compiler cache client for over three minutes with no active compiler. The Mac coordinator confirmed the stall and stopped that job. I verified the client, build and lock holder exited and the shared cache stayed up.
  - The compiler driver and cache client held about 26 MiB resident. This freed a build slot. The evidence does not explain the swap spikes.
- 2026-12-27T09:12Z done
- 2026-12-27T09:18Z The T178 storage checks finished at 09:17:08 UTC and released the slot. Their Linux session peaked at 6,145 MiB. At 09:15:56 the session held 4,145 MiB including 4,119 MiB of files. Linux reported 8,760 MiB cached across the machine and its host helper held 8,052 MiB resident.
  - Between 09:10:10 and 09:17:08 the Mac wrote about 5.50 GiB to swap. Several jobs overlapped. OS has the measurements. The group threshold alone cannot establish how much memory the Mac needs.
- 2026-12-27T09:19Z A finished Files assignment still appeared to have a mailbox listener. I checked its empty queue, task and process list. No matching program was running. I removed the stale registration and left the messages intact. This does not count as a memory saving.
- 2026-12-27T09:30Z Two OS jobs overlapped at 09:28 UTC. The Mac reported warning pressure and wrote about 785 MiB to swap in five seconds while the disk build and root storage tests ran, each with a 6 GiB threshold.
  - OS temporarily reduced the shared lock from two slots to one for subsequent work. I verified the slot file. The current jobs keep running. Mac will defer its disk rehearsal until pressure is normal and other disk work has finished. OS will restore capacity once its jobs are done and swap has settled.
- 2026-12-27T09:40Z After the overlapping jobs exited, the virtual machine helper fell from 12.85 GiB resident at 09:32:24 UTC to 1.08 GiB at 09:40:35. Pressure was normal at both readings.
  - The swap write counter was unchanged from 09:38:54 to 09:40:35. The jobs were already running when OS reduced the limit. Compare later jobs before attributing the change to the limit.
- 2026-12-27T09:54Z From 09:49:28 to 09:54:01 UTC the Mac reported normal pressure at each check and its swap-out count stayed flat. Both pairs of Apps watches were live after the two Preview workers retired theirs.
  - OS confirmed the new T1980 guest is running a test and has an owner to stop it on completion. Its log was advancing. OS will check again in half an hour. I left it running.
- 2026-12-27T10:02Z The Mac wrote 4.01 GiB to swap between 09:54:20 and 09:58:41 UTC. The Mac coordinator confirmed its image build ended at 09:58:35 and the disk rehearsal queued behind the new OS test. The two readings cannot isolate the cause.
  - I saw the test guest exit and the rehearsal start in its place. Only one guest was present at each reading during the handoff. I left the active work running.
- 2026-12-27T10:03Z More precisely, I counted at most one guest. The 10:02:24 and 10:02:26 samples had none between the OS test and the Mac rehearsal. The swap-out counter was unchanged at the handoff.
- 2026-12-27T10:03Z All 91 samples from 10:00:37 to 10:03:42 UTC showed normal pressure. During those 185 seconds the Mac wrote 3.25 MiB to swap and swap use fell by about 245 MiB. Only one test VM was present at a time.
  - The earlier 4.01 GiB of writes fell outside that sampling window. Separating jobs limits overlap. It does not establish what the image build needs by itself.
- 2026-12-27T10:15Z Between 10:11:50 and 10:15:20 UTC the Mac wrote no new pages to swap and use fell by 600 MiB. Pressure was normal at each reading. The file event service dropped from about one core to nearly idle on its own.
  - I measured 21 task and 21 message listeners at about 635 MiB together across all areas, including compressed memory. Each name had at most one listener of each kind. Both Apps pairs were live.
  - The OS test recorded a twentieth check after 101 seconds of silence. Its phase timeout is 600 seconds. I left it running.
- 2026-12-27T11:01Z OS restored the second shared slot at 11:00 UTC after the two larger jobs finished. I verified two slots, a guest and a test in progress, and more than 16,500 MiB available in the build machine. The Mac showed normal pressure and no new swap writes from 10:30:47 through 11:01:49 UTC.
  - OS retained the 6 GiB soft threshold for disk and image jobs and keeps image work separate from native renderer builds. Report a renewed increase in swap to OS for a return to one slot.
- 2026-12-27T11:14Z From 11:02:14 to 11:13:19 UTC swap usage grew by 3,320 MiB and the Mac wrote 10.06 GiB to swap. OS restored one heavy slot at 11:13:39. I verified the setting. OS confirmed account tests involving disk images, a 1 GiB test machine and small builds. Kit, Mac and Apps had no local builds. The share due to the file cache was not measured.
  - One account test had lost its parent. Its executable and working directory were gone, with 100 sleeping threads and 169 MiB resident. Asked OS to retire that test separately.
- 2026-12-27T11:14Z By 11:14:12 UTC the orphaned test had exited. I checked again at 11:14:36. There was no replacement orphan from the account tests or emulator. The swap-out count had stayed flat since 11:13:19 and memory pressure was normal at both ends.
- 2026-12-27T11:37Z Even with one slot, from 11:33:10 to 11:35:43 UTC the host wrote 4.05 GiB to swap. OS identified local account tests using disk images and moved those tests to GitHub. I confirmed the shrink test and wrappers were absent at 11:36:28.
  - The swap counter held steady from 11:36:03 to 11:37:21. The later account unit tests used the shared slot. At the latter check, 22 task and 23 message listeners used about 659 MiB combined including compressed memory. There were no repeated listener names within either group.
- 2026-12-27T23:22Z Memory pressure delayed the small T2242 and T2243 checks. OS confirmed a short account test and two worktree creations. Kit and Mac reported no active heavy work. The build machine returned to idle.
  - From 23:21:00 to 23:22:32 UTC the host wrote no further pages to swap. The filesystem event service was using about 6 to 7 GiB of resident memory. I found no orphaned test or emulator to stop. Left system processes alone.

## Result

Retired 122 redundant Apps listeners. Both area watches still receive messages and cover the current design threads. Keep each delegated watch only while its agent is working.

A later pass retired three more redundant mailbox waits, bringing the Apps total to 125. The other coordinators stopped stalled jobs in their own areas. Keep full image work separate from local builds and measure the remaining peaks during the storage tests.

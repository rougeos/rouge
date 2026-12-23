---
id: T540
title: Remote machine: waiting jobs run in the order submitted
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:02Z
---

## Goal

A bottleneck measured by the coordinator on 2026-12-22 at 16:17Z: the remote build machine had 2 jobs running and 10 waiting, and a job submitted at 16:01Z was still waiting while one from 16:12Z ran.

The cause, read in the tool: a waiting job polls for a free slot's lock, so the slot goes to whichever job polls first after it frees, not to the oldest.

With the account's workflow runners scarce (T492), every agent proves its work on this machine, so the order matters: a landing's proof can wait behind a probe.

Wanted: waiting jobs take a slot in the order they were submitted. And one step of priority, used only by the coordinator's word: a job marked as a landing's proof goes before the others that wait.

Also to answer with a measurement, not to build yet: what a third slot would need (the machine has 22 GB free and each slot holds about 11; a job's container may use 6.6 GB of memory).

## Done when

- [x] Waiting jobs start in the order submitted, shown by a test of the job script with several waiters
- [x] A landing's proof can be marked and goes first; the tool's help and kit/docs/remote.md say when that is allowed
- [x] The list shows each waiting job's place
- [x] What a third slot would cost in disk and memory, measured, as a line for the owner

## Log

- 2026-12-22T16:27Z Found by the performance agent and checked by the coordinator: 'the machine cannot be reached' was the remote-access tool refusing a new window, since our session there was at its limit of 64: 56 of them left over a day ago by the agent of a finished task (T180), which our own sweep never closes because it only closes the tool's own windows. Our tool reads any failure as unreachable. The coordinator allowed closing those 56 leftovers of ours (each inspected first, anything with a running process left alone; nothing else on the machine touched). The tool will say when the session is full, retry reads, never submit a run twice, and sweep any idle window of ours older than a day.
- 2026-12-22T16:32Z The 'machine cannot be reached' since about 16:06Z, reproduced: eight status calls at once all failed after 52 s, and so did one alone.
  - The remote-access tool answered 'the session already has its maximum of 64 windows' (409). The session held 55 windows labelled t180f<n>, one t180ls (T180's agent, all over a day old), one shell and 7 of ours. Our tool read any refusal as unreachable.
  - On the coordinator's word, closed the 56 t180 windows after reading each block's process: all ended (last_exit 0, no child). The session went from 64 windows to 8; a status call answered in 1 s.
  - In the tool (branch, not pushed yet): a refusal before a block is made is asked again with backoff (7 tries, 274 s measured against the full session, then exit 5 'no answer ... try again later', distinct from 3 'cannot be reached'). A run's start is never given twice: if its answer is lost after its block was made, status of its id tells whether it started.
- 2026-12-22T16:32Z The 56 leftover windows are closed by the performance agent (each block inspected first: all had exited, none had a process running); the session holds 8 windows; a status call answers in a second. The fourteen agents that use the machine and the apps coordinator are told. Calls failed for every agent from about 16:06Z to 16:32Z.
- 2026-12-22T16:42Z Branch kit/t540-remote-order, head fb9163fa, three commits marked [skip ci], no workflow run.
  - The line: a waiting run takes a slot only when it is first. The order is the run's id, which begins with its start time, with a landing's proof (--proof) first. A waiter touches runs/ID/queued every 2 s, and one not touched for 10 s is passed over as dead.
  - Stub test (the job script with flock on a test folder, in a throwaway container, no slot held): two holders, five waiters started out of order, one waiter killed with -9, one dead entry and a proof started last. They got their slots as: the proof, then 0001 to 0005 in order. The killed one was passed over within 10 s.
  - On the machine: a run of mine went through the line ('place 1 of 1', then a slot, then passed). status and list print 'waiting for a slot: place N of M'. A run from an older tool shows 'outside the line (started by an older tool)'.
  - list now shows every run whose container is up before the 20 newest others, so a long waiter no longer drops off it. It prints one line for each command, and the session's window count against its 64.
  - Calls: a refusal before any block is made is asked again with growing waits. A start is never given twice. Exit 5 means 'no answer, try again later'; exit 3 means 'cannot be reached'. The sweep closes any window over a day old whose programs have all ended.
  - kit/docs/remote.md says all of this and says --proof is on the coordinator's word only.
- 2026-12-22T16:42Z What a third slot would cost (measured 2026-12-22, not built):
  - Disk: about 11 GB. Each slot holds that today (11.0 and 11.7 GB), at most 13.4 GB by the tool's bounds. With 24 GB free and the 15 GB floor, about 2 GB must be freed first; 3.1 GB of images are unused.
  - Memory: up to 6.5 GB more. Of 1,840 runs, the median peak was 1.0 GB, one in four went over 3.8 GB and one in ten reached the 6.5 GB limit. Three at the limit (19.5 GB) fit in the Linux VM's 31.4 GB. But the host's 36 GB already held 21.7 GB compressed with the macOS test VM up.
  - Processors: three runs of 6 cargo jobs fill the VM's 18.
- 2026-12-22T16:42Z checked: Waiting jobs start in the order submitted, shown by a test of the job script with several waiters
- 2026-12-22T16:42Z checked: A landing's proof can be marked and goes first; the tool's help and kit/docs/remote.md say when that is allowed
- 2026-12-22T16:42Z checked: The list shows each waiting job's place
- 2026-12-22T16:42Z checked: What a third slot would cost in disk and memory, measured, as a line for the owner
- 2026-12-22T16:44Z Sweep made positive, at the coordinator's review: a window over a day old is closed only when each of its blocks answers `process` with a last_exit and no child. Each window closed that is not the tool's own is named on stderr with its label and age. Head 4c3e8ade [skip ci].
  - On 2026-12-22 the session's 'shell' block answered with child, foreground and last_exit null: it is left.
  - The sweep against the real session, with closing intercepted: of 8 windows, it would close none.
  - The sweep against made-up windows: it closes only the ended one over a day old and our own over 15 minutes; it leaves a shell, a block with neither child nor exit, an unreadable block and an ended block 2 h old.
  - Stub test of the line, run again: the proof first, then 0001 to 0005 in order.
- 2026-12-22T16:45Z Landed on main as bde108aa from 4c3e8ade, on the coordinator's reading of the whole diff and the agent's tests (the workflow does not exercise this tool): the line's stub test (a proof first, then five waiters in order, a killed one passed over within 10 s), one real run through the line, a call against the full session (exit 5 after 274 s), and the sweep run against the real session with closing intercepted (none of its 8 windows closed; the idle shell left). Not seen: a start whose answer is lost, and the sweep closing a real window. Sixteen agents and the apps coordinator are told to merge main before their next call. A third slot would cost about 11 GB of disk and up to 6.5 GB of memory, and memory is the limit (the host holds 21.7 GB compressed with the macOS test VM up).
- 2026-12-22T16:45Z done
- 2026-12-22T17:11Z Run 20261222-170341-36c4 (kit/t061-frost, --proof) failed after 55 s. The cause is its own command, not the tool or an older copy of it.
  - The command is 'echo <base64> | base64 -d > /tmp/t061-job.sh && bash /tmp/t061-job.sh'. The base64 decodes to the tool's own job.sh, identical to main's (sha256 bfc78348c559357c).
  - So the set-up ran properly as root: it took a slot, and job-ci.sh printed its lines. Then the command ran job.sh a second time as the user ci. That second copy queued again ('place 1 of 7'), and could not replace /src or use runuser.
  - The exit 1 is the command's own verdict. Two more runs carry the same command: 20261222-164316-b95b and 20261222-170943-1b36.
  - The machine's job.sh was written at 17:10Z and matches main's, so no older copy had rewritten it.
- 2026-12-22T17:20Z Follow-up, on the coordinator's word: kit/t540-own-job, head 21a30c14 [skip ci].
  - Each run executes its own copy of the job scripts, runs/ID/job.sh and job-ci.sh. They are this driver call's own copies (bin/*.PID), so no other copy of the tool can change what a waiting run will execute. bin/ keeps the shared ones for runs started by older tools.
  - job.sh refuses a second run in a container, or a run as a user other than root. job-ci.sh refuses a second run. Either exits 2 with 'this is the tool's own set-up script, run by the run's command; send only your own steps'.
  - kit/docs/remote.md: a command is the agent's own steps only.
  - Stub tests in a throwaway container: the line kept its order (the proof first, then 0001 to 0005). The three refusals each printed the message and exited 2, and wrote nothing to the run's log.
  - The three T061 runs that ran job.sh as their command came from my own scratch file. My stub tests had written the tool's job.sh under the plain name job.sh in the session's shared scratchpad, most likely over the T061 agent's file of that name. Removed; my scratch now stays under my worktree's build/t540/.
  - Proof job 20261222-171410-3f89 on the machine is waiting for a slot.
- 2026-12-22T17:32Z Proof job 20261222-171410-3f89 on kit/t540-own-job (21a30c14) passed. It waited about 25 minutes in the line behind the landing proofs.
  - PID 1 is 'runuser -u ci -- bash /kr/runs/<id>/job-ci.sh', so the run executed its own copy. Its folder holds job.sh and job-ci.sh.
  - The run's job.sh differs from the shared bin/job.sh at line 3: another caller with main's tool had rewritten the shared one while this run waited, and the run kept its own.
  - From the command, job.sh run again exits 2 and so does job-ci.sh, each with 'this is the tool's own set-up script, run by the run's command; send only your own steps'. The run itself then ended with its own verdict (exit 0).
- 2026-12-22T17:34Z Follow-up landed on main as 9e04d770: a run executes its own copy of the job scripts, and the set-up scripts refuse a second run in a container with a message that says why. Proven on the machine (171410-3f89): the shared script was rewritten by another caller while the run waited, and the run executed its own copy.
- 2026-12-22T20:00Z 2026-12-22, 19:49Z to 20:00Z: both job slots of the remote machine lost their git records, and nine jobs of six agents failed at their checkout. Cause: a job ran 'git worktree prune' inside its container, where the slots' real paths do not exist.
  - Repaired by the coordinator on the machine: each slot's record made again over its own files, target folders kept.
  - So that it cannot happen again: the slots are locked (a prune respects a lock), the tool repairs a slot that lost its record, and the doc says what a job must not run. Tried on a throwaway repository: broken the same way, repaired, pruned, checked out.
- 2026-12-22T21:02Z The remote machine fell under its 15 GB floor (14 GB free of 460) and refused a job at 21:01Z. The coordinator removed six leftover folders of landed tasks from the two slots (1.3 GB) and the tool's unused older environment image: 16.5 GB free. The framework's whole footprint there is about 27 GB plus one 3.4 GB image; the rest of the disk is not the framework's. Agents now remove their own scratch at the end of each job.

## Result

Waiting runs on the remote machine take a slot in the order started, a landing's proof first; status and list say a run's place; a refused call is asked again and a full session is told from an unreachable machine; a start is never given twice; stale windows are swept. On main as bde108aa. The cause of the day's 'cannot be reached' (the session at its 64 windows, 56 of them a finished task's) is in the log, with what a third slot would cost.

---
id: T693
title: An app that stays running cannot be opened for two minutes after three starts in a minute
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-24T06:05Z
---

## Goal

Opening an app that stays running (Files today) always works, however often it was started before.

Seen on the lab PC on 2026-12-23, on main's image d2087c0bd: Files' unit allows three starts in 60 seconds (StartLimitBurst=3, StartLimitIntervalSec=60, written by kit-react service-files), and systemd counts every start, clean ones too. The fourth is refused with 'start-limit-hit'. The bus is not told, so it holds the call until its own limit of 120 seconds, and every click in that time hangs with it.

A person gets there by quitting and opening Files four times in a minute, or after three crashes in a minute.

## Done when

- [x] Ten starts of Files in a row after clean stops all open a window, with no wait
- [x] A click right after a crash is answered, also after many crashes
- [x] An app that crashes at every start is started again more and more slowly, never in a tight loop
- [x] bus.rs (QUIET_FOR), opens.md, app-lifetime.md and the unit writer's test say what holds now

## Log

- 2026-12-23T08:42Z assigned: t486-app-lifetime
- 2026-12-23T08:42Z started
- 2026-12-23T08:44Z Begun on kit/t693-start-limit, from main. The coordinator's values are taken for a kept app, and no start limit for the others either.
  - A loop found while reading, in our own launcher: a start from a terminal asks the manager to start the unit every 200 ms for 10 s while nobody holds the name (bus.rs, through_unit). A start asked for does not wait the manager's restart delay. With no start limit, one command on an app that dies before it owns its name could start it up to fifty times. It will ask less and less often.
  - What a refused start costs is measured first (job 20261223-084400-8882), then QUIET_FOR is chosen from it.
- 2026-12-23T09:10Z Written, on kit/t693-start-limit at 1ab62448d (main merged in); its check is in line on the build machine (20261223-091013-f893).
  - Every app's unit: StartLimitIntervalSec=0. A kept app's: RestartSteps=5, RestartMaxDelaySec=30s.
  - A start from a terminal asked the user manager for the unit every 200 ms for 10 s while nobody held the name: up to 50 starts of an app that dies at once, now that nothing stops them. It asks six times now, each wait twice the last.
  - QUIET_FOR (how long a start by the bus stays when all its calls were refused) is 10 s, was 60 s. It was 60 s only to be no less than the limit's interval. Measured (20261223-084400-8882, 32 starts):
  - such a start takes 10 to 30 ms of processor time and none while it waits; it holds 28 MB of its own, a kept app's 17 MB;
  - a call that finds it waiting is answered about 25 ms sooner than one that starts the app, so a long wait gains little.
- 2026-12-23T10:09Z Checked on the build machine (20261223-091013-f893, 1ab62448d): the cli's 51 tests, kit-core's 28 of launches, the launches part 111 PASS, 0 FAIL, 3 UNJUDGED (the container makes no other root).
  - Merged with main since: 85d171226.
  - Two readings of that job said nothing and are run again, at the end of T630's job, with this change applied there: systemd's own reading of the units (it had no runtime folder), and the count of a terminal start's asks (its session had ended).
- 2026-12-23T10:10Z Read whole and accepted by the coordinator at 85d171226; two comments corrected, no code: 2dfbfe821. It goes into the coordinator's next joint run.
  - The two questions for the image or the lab machine are passed to the OS coordinator: ten starts and quits of Files in a row; whether the bus learns that an app died before it owned its name.
- 2026-12-23T10:14Z OS coordinator: the second reading, on the lab PC (dev image c972fac7a, dbus-daemon, systemd 261), with throwaway services called over the session bus.
  - The bus does not learn that a service died before it owned its name. It holds the call for its whole 120 s, whether the program ends with an error, crashes after 0.3 s, is missing, or its unit is Type=dbus or Type=exec
  - A remedy, tried: the unit has OnFailure= to a small helper that takes the app's name on the bus and leaves. The bus then answers everyone who waits, with 'Message recipient disconnected from message bus without replying'
  - Measured with it: 47 and 59 ms for an error at once, 401 and 408 ms for a crash after 0.3 s, 357 ms for a unit with Restart=on-failure, at each of its failures. A second call is answered the same way
  - The first reading (ten starts and quits of Files) waits for the change in an image
- 2026-12-23T10:44Z The two readings repeated: systemd reads the units of a kept and of another app with no remark, and names both keys when they are wrong. A start from a terminal whose app never owns its name asks for the unit 6 times in 10 s; at the old fixed 200 ms, 48 times.
- 2026-12-23T11:14Z On main as 4b45192a (run 51307499335, both processors and macOS). No unit has a limit on its starts now. What is left is seen on the image: the base system's coordinator runs ten starts and quits of Files in a row once an image holds it, then this closes.
- 2026-12-23T11:14Z blocked: ten starts and quits of Files in a row on an image that holds it (the base system's side, at its next pin)
- 2026-12-24T01:12Z On the test PC, with the image that holds the change: 80 clean stops and starts of Files in a row, every one opened a window, no wait.
  - A press while Files closes: 6 of 6 opened.
  - A press within about a second after a crash is lost, 7 of 7, when sent straight over the bus: the dying program keeps its name until its memory is written out, and takes the call with it. Sent to the desktop's coordinator with two ways out.
- 2026-12-24T01:35Z The press right after a crash, begun on kit/t693-dying-owner: first a trial on a hosted runner of what the kernel shows of a program while its memory is written out.
- 2026-12-24T01:39Z A press right after a crash: written on kit/t693-dying-owner 75bfe756e, being checked in gh-51484308561 (the opener's tests three times, the launches and lifetime parts, and once with the look taken out).
  - Before it sends, the opener looks at the process that holds the app's name. The kernel says when that process's memory is being written out or let go, and from then on none of its code runs. To such a one nothing is sent; the opener waits until it is gone, 10 s at most, and has the app started.
  - How it is known that the first press was not handled: there is no first. A press is sent once, to the next process. The unit's state was not used: it cannot tell an app that crashed before the press from one that the press crashed.
  - Known limit: a crash in the moment between the look and the call is answered "not known", as today, and nothing is sent again.
  - Measured on two hosted runners, which write a crashed program out through the same service as our image: that state covers the whole time from the crash until the name is free, 0.4 to 0.5 s for a program of 300 MB and 1.9 to 3.4 s for one of 1.5 GB.
- 2026-12-24T01:57Z The press after a crash, first check (gh-51484308561): a file opened in an app of ours that has just crashed, its 400 MB being written out, goes to the app's next process, once, in three runs of three (0.4 s of waiting). The opener's other tests pass, and the launches and lifetime parts but for one line.
  - That line is mine: a process that has ended and is not reaped yet was called dying. Nothing came of it, but it waited where it need not; repaired. The run with the look taken out said nothing, for a mistake in my job's script. Both again now.
- 2026-12-24T02:15Z The second item (a press right after a crash) is checked at 56ded5310 on kit/t693-dying-owner, hosted job gh-51487112615.
  - The opener's tests twice: 34 pass, 0 fail, 1 skipped each time; the press while the crashed app is still there goes to its next process, once.
  - The launches part: no failure. The four not judged need rights that the hosted machine does not give.
  - With the look at the dying process taken out, that one test fails, and no other.
  - The process that has ended and is not reaped yet is no longer called dying: the check that found it passes.
  - Ready to land; it needs no renderer pin.
- 2026-12-24T05:05Z checked: Ten starts of Files in a row after clean stops all open a window, with no wait
- 2026-12-24T05:05Z checked: A click right after a crash is answered, also after many crashes
- 2026-12-24T05:05Z checked: An app that crashes at every start is started again more and more slowly, never in a tight loop
- 2026-12-24T05:05Z checked: bus.rs (QUIET_FOR), opens.md, app-lifetime.md and the unit writer's test say what holds now
- 2026-12-24T05:05Z done
- 2026-12-24T06:05Z Seen red once: "a press while a crashed app is still there goes to its next process, once", in job gh-51518995489 on the next batch (arm64). Repeated there: 40 of 40 alone and 3 of 3 with the whole set (gh-51521356228), and green in the full runs of the day on both processors. The first job kept no message, so the cause is not known. If it comes again, its message is read before anything is changed.

## Result

On main in b872116c4: a press right after a crash is answered by the next process, once; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). The base system's readings on the lab PC are on T693's log.

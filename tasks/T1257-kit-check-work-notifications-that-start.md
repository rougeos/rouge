---
id: T1257
title: Kit — Check work notifications that start a thread per short edit
status: in-progress
owner: t1257-work-line
area: kit
created: 2026-12-24
updated: 2026-12-24T05:52Z
parent: T1253
---

## Goal

Notes T978 needs a synchronous decision before a save. Announcing work only after a failed edit can lose that edit during Quit (T1251). T1253 registered and cleared work around each SQLite update with the current native module. On each of three runs, 96 spaced writes started 96 work threads outside the sandbox. The sandbox marker started none.

Check whether the same cost occurs with the login service responding. Consider a brief reuse of the thread or a similarly small internal change if that helps. Keep the application’s public contract and the decision at Quit intact.

## Done when

- [ ] With a controlled service, measure thread starts, requests and delays for a burst, spaced writes and sustained work. Confirm whether changes are worth making and give Apps the result.
- [ ] If changing the implementation, check that clearing still releases the login service line promptly, a continuing draft stays protected and a new request cannot begin after Quit. Check idle cost and both Linux targets.

## Log

- 2026-12-24T05:37Z assigned: t1257-work-line
- 2026-12-24T05:37Z Read by the coordinator (work_line.rs): each start of work begins a thread, a connection to the system bus and a request to the login service, and its end drops all three. For a save under a millisecond that is wasted three times.
  - The change to try: the line is asked for only once the work has lasted a quarter of a second, and the thread stays a few seconds after the work to take the next.
  - Work shorter than that needs no line: at the end of a session an app has 200 ms to finish.
  - The decision at Quit is made in the app itself and at once. It does not change.
- 2026-12-24T05:38Z started
- 2026-12-24T05:40Z Change written and pushed (kit/t1257-work-line, a0029cb01): the line is asked for after 250 ms of work, the thread stays 5 s. Before/after figures and five faults are in hosted jobs gh-51519738217 (arm64) and gh-51519750703 (x86_64).
- 2026-12-24T05:52Z After Apps' reading: the line is asked for after 100 ms of work, not 250. The guide says plainly what that leaves open: a sign-out chosen in the first 100 ms of a piece of work does not ask. Quit in the app itself is decided at once, as before.

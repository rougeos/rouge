---
id: T584
title: Launch serving: bounds against one misbehaving local client
status: in-progress
owner: launch agent
area: kit
created: 2026-12-22
updated: 2026-12-23T00:28Z
---

## Goal

From the second outside reader's second look at the launch work (T558): four ways one local process of the same user, not sandboxed, can keep an app's launches from being served. None gives it anything it could not do by killing the app, so they did not hold T558; each is a bound the code's comments claim and does not have.

- Reading a caller looks for a file under the caller's own root with no time limit: a caller whose root never answers holds the serving thread for as long as it lives.
- The limit on questions about callers is one for all callers, and only refused callers are remembered: a flood of calls from one connection uses it up for everyone.
- An open is judged on the serving thread for up to ten seconds, and an activate behind it waits past its own two.
- A start with no window that finds its name held by a process that runs none of the app's code (a start whose calls were refused, waiting its quiet time) is told all is well and ends; the app is then not running.

Also from that look: a message that is no launch at all (a ping, an introspection) to a stopped app's name starts it as a start by hand does, with its window.

## Done when

- [ ] The caller's read is bounded off the serving thread; a caller that was allowed is remembered by its unique name and costs no question again; a check for each
- [ ] A slow open does not hold an activate past its bound: the design chosen and written first (judging off the serving thread, or one open in flight with the rest refused at once)
- [ ] A start with no window reaches a process that holds the name without the app's code, and is sent again when that process is ending: the call it uses named with its licence to exist, since it is a new thing a client can ask
- [ ] A message that is no launch: decided with a measurement of what the bus library lets us see, either noted as a refusal for a start by the bus or written as a limit with its reason
- [ ] Both outside readers on the serving file as landed, before merging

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

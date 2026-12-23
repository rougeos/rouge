---
id: T584
title: Launch serving: bounds against one misbehaving local client
status: in-progress
owner: launch agent
area: kit
created: 2026-12-22
updated: 2026-12-23T00:22Z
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

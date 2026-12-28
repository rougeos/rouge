---
id: D237
title: Apps call our own services through one typed client in the framework
status: decided
date: 2026-12-23
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: [D248]
refines: [D228]
specs:
  - specs/13-app-framework.md
  - os/docs/service.md
---

# D237: One client for our own services

An app written in TSX calls a service of the base system (the one that lists, installs and refreshes apps is the first) through two calls in the framework's `@rouge-kit/system` package: one for a request with one answer, one for a request that reports progress before it ends. The types of a service that two apps use live in one file of that package. It is a client for our own services only, and never a general binding to the system's message bus.

**Status:** decided on 2026-12-23 by the kit coordinator, on the design of task T817, which the base system's coordinator read and agreed to. Being built. The owner may change it.

## Context

The base system's services speak Varlink: one JSON object each way over a local socket, one call a connection, with several answers when the caller asks for progress. The App Store and Settings both need the service that keeps the installed apps, and more services will follow.

Without a shared client, each app would write its own socket code, its own reading of half-received answers, and its own copy of the service's types. The apps' coordinator asked for one before writing any.

D228 gave apps system values through typed sources and said that those are never a general binding to the bus. This is another need: an app asks for something to be done, and has to know what became of it.

## Options considered

1. **Each app talks to the socket.** Nothing to build in the framework.
2. **A helper process, as for system values (D228).** One more process between the app and the service.
3. **A client in the app's own process, in plain Node.** No native module and no new package.

## The decision

The third.

- The result of a call says first whether the service may have acted: *done*, with the answer; *failed*, with the service's own error as it came; *not sent*, when nothing happened; *unknown*, when the request was sent and its end was not seen.
- The framework never sends a request again by itself. Whether to ask again is the app's choice, and the person's.
- Every answer is read by the service's own reader before an app sees it, and a test holds that reader to the service's published interface file.
- A call has a time limit, written in its definition, and an answer has a largest size.
- A fake service for tests is part of the package.

### The second step: a value that changes by itself

Added on 2026-12-24 by the kit coordinator (task T1137). The first need was the one switch for automatic brightness in Settings, whose choice the power service keeps, and which another app or a sign-in elsewhere may change while the page is open.

- A service that tells its whole state at once, and again at each change, can feed a **typed source** (D228). An app reads and sets it with the same two hooks as the battery and the sound. No socket, method or error name shows in the app.
- One subscription serves the whole process, from the first reader to the last.
- **When the subscription is lost, the value is unknown at once**, since a change may have been missed. It is asked for again after a second, then more and more slowly, up to every 30 seconds. A service that is still not there after the first second is said to be missing.
- An answer that cannot be read makes the value unknown. It never stands for "off".
- **A write is one call, and the value shown stays the confirmed one.** The write is over once the service has told the value it led to. Writes go one at a time, and of those that wait only the last is sent.

This is not the framework sending a request again, which it still never does: a subscription only reads.

## Why

- **The first question after a fault is whether anything happened.** An install that may have run must not be shown as one that failed. Four outcomes say it; a thrown error would not.
- **A helper protects the app from a library that could fault.** Here there is none: a socket and JSON are read by the runtime itself. So the reason for D228's helper does not hold, and the process would only cost memory.
- **A lost subscription is unknown, and not the last value.** A switch that shows an old choice as today's is wrong without saying so. An app may keep its row in place, disabled, until the value is back.
- **Two copies of the same types drift apart.** One file, tested against the service's own interface, makes a change of the service visible in the framework's checks.

## What it costs, and what is accepted

- **A sandboxed app with no access cannot tell "not allowed" from "not there".** It sees no socket at all. The service gives an app its access through the image.
- **When a connection ends early, an app may only know that it does not know.** For a request that only reads, asking again is safe. For one that changes something, the service's page says so call by call.
- **The framework names the services it has types for.** A new service that two apps use is a change in the framework.
- **Each app that watches a service holds one of its places.** The power service takes eight for a person. One app too many is told that the value is not known, and asks again.
- **Not settled:** how a long list that changes by itself (the installed apps, while an install runs) is watched. The second step above suits a small state told whole each time. It is designed with the screens that need it.

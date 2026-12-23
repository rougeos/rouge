---
id: D237
title: Apps call our own services through one typed client in the framework
status: decided
date: 2026-12-23
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: []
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

## Why

- **The first question after a fault is whether anything happened.** An install that may have run must not be shown as one that failed. Four outcomes say it; a thrown error would not.
- **A helper protects the app from a library that could fault.** Here there is none: a socket and JSON are read by the runtime itself. So the reason for D228's helper does not hold, and the process would only cost memory.
- **Two copies of the same types drift apart.** One file, tested against the service's own interface, makes a change of the service visible in the framework's checks.

## What it costs, and what is accepted

- **A sandboxed app with no access cannot tell "not allowed" from "not there".** It sees no socket at all. The service gives an app its access through the image.
- **When a connection ends early, an app may only know that it does not know.** For a request that only reads, asking again is safe. For one that changes something, the service's page says so call by call.
- **The framework names the services it has types for.** A new service that two apps use is a change in the framework.
- **Not settled:** how a list that changes by itself (the installed apps, while an install runs) is watched, and what is shown while it is out of date. It is designed as a second step, with the screens that need it.

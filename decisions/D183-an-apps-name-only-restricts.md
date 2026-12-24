---
id: D183
title: A service trusts an app's identity only to restrict, never to grant; an unsandboxed program is the person
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D405, D413]
refines: []
specs:
  - specs/32-guarantees-base-system.md
---

# D183: A service trusts an app's identity only to restrict, never to grant; an unsandboxed program is the person

When a service of the operating system decides whether to answer a caller, a program running outside a sandbox counts as the person who runs it, and nothing more precise. The identity of an app may be used to give a sandboxed app less than the person's own programs get; it is never used to give one named app something the person's other programs are refused.

**Status:** decided on 2026-12-21 by the owner, answering task T249, with a condition that is not designed yet: no unauthorized program may be able to run outside a sandbox ([Q170](../specs/open-questions.md)).

## The decision, in the owner's words

The owner chose the first of three options put to them, "Restrict only: an unsandboxed program is the person; an app's name can only take rights away", and added:

> "We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?"

## Context

The question came from designing how a service learns who is calling it (task T213, the way another team adds a service to the OS). A service can read, from the kernel, the user a caller runs as and the group of processes it sits in, and the name of that group says which app it is.

Tested on our image: a program that a person runs outside a sandbox can place itself in the session's own group, or in a group named after any app, because that part of the process tree belongs to the user to arrange. So a service cannot tell the desktop, a terminal, or one unsandboxed app from another of the same person. It can tell two things for certain: the person, and whether the caller is inside a sandbox (a sandboxed app cannot move itself out of its group).

A second measurement (task T255) showed what an unsandboxed program of a person can already do to that person's next session on our image: plant a file that replaces the image's portal service, a sound-server configuration that runs a command at every session start, a unit drop-in, and a per-user override that widens any sandboxed app's permissions.

## Options considered

1. **Restrict only.** An unsandboxed program is the person; an app's name can only take rights away. Rules of the kind "only the Settings app may change this" wait until apps are started by a launcher the OS controls.
2. **Also grant by app.** Design now a way for the OS to vouch for which app is calling, before services ship. More work before the first service.
3. Discuss it first.

## Why this option

The owner chose the first and gave no reason beyond the choice and the condition above. The reasons it was put forward with, by the coordinator of the base system: it is the only rule the tests support today, since a grant by app name is only as strong as the weakest unsandboxed program of that person; it costs nothing now, because every app is to be sandboxed and development tools run in containers, so the only unsandboxed programs of a person should be the desktop's own; and the stricter kind of rule can be added later without undoing this one.

## What it costs, and what was accepted

- No service may be written, for now, to answer one named app and refuse the person's other unsandboxed programs. Where the product wants that ("only Settings may ask"), it waits.
- The four ways into a person's next session listed above are accepted under this rule, because a program that can use them is already the person. They become faults the day the OS is meant to tell unsandboxed programs apart.
- The weight moves to the owner's condition: what is allowed to run outside a sandbox at all.

## The condition, not designed

Since 2026-12-23 the condition is a decision of its own: only the system's own programs run outside a sandbox ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)). What follows is what was known before it.

The orchestrator's observations, none decided (Q170, board task T276).

- **"Signed" has to mean something a kernel can check.** The image's own programs sit in a tree whose every file is verified against a digest that our signature covers. The kernel can be told to execute files from such a verified tree only; whether our kernel is built for that has not been checked. That would make "authorized" mean "in the signed image", which is the narrowest reading of the owner's idea and the one that needs no new signing scheme.
- **Running code is more than executing a file.** A script handed to a shell or an interpreter that the image ships executes no new file, and neither does a library loaded into a program of ours or a configuration that makes one of our own programs run a command. The four ways above are all of that kind. A rule about signed programs closes none of them by itself.
- **Where a file can be written and then run today** (a person's own folder, the temporary folders, the runtime folder) has not been measured.
- **Developers must still build and run their own code.** The product's answer is already that development happens in containers; the rule would make that the only place, on a product image. The development image needs its own answer.
- **Sandboxes are the other half.** "Outside of the Flatpak or Podman sandboxes" assumes a sandbox cannot be widened by the program inside it or by another program of the person; the per-user override above shows one that can today.

## Links

- How a service learns who is calling, and the tests: the services guide, `os/docs/service.md` (lands with task T213).
- The guarantees this rule serves: [specs/32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), section 1.
- Open design: tracker Q170; board task T276. The question as put to the owner: board task T249.

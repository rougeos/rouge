---
id: T249
title: Who is calling a service: an unsandboxed program is the person; an app's name only restricts
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T07:19Z
---

## Goal

A security stance for the whole product, found while designing how a service learns who is calling it (T213).

Tested on our image: a program that a person runs outside a sandbox can place itself in the session's group of processes, or in a group named after any app, because that part of the process tree is the user's own to arrange.

So a service cannot tell the desktop, a terminal, or one unsandboxed app from another of the same person: it can only tell the person, and whether the caller is inside a sandbox (a Flatpak app cannot move itself).

The rule that follows: a sandbox is a restriction, never a grant.

A service may refuse a sandboxed app what the person's own programs may do; it may never give one named app something it refuses the person, because any unsandboxed program of that person can pretend to be that app.

Rules of the kind 'only the Settings app may ask for this' then wait until apps are started by a launcher the OS controls.

The services brick is being built on this rule, since it is the safe one; the question is whether it is the product's rule

## Choice

When a service decides whether to answer a caller, may it trust an app's identity to grant something (for example: only the Settings app may change this), or only to restrict (a sandboxed app gets less than the person's own programs)?

Tested on our image: any program a person runs outside a sandbox can pass for any app of theirs, so a grant by app name is only as strong as the weakest unsandboxed program.

My lean: restrict only, for now.

It costs nothing today (every app is to be a sandboxed Flatpak and dev tools run in containers, so the only unsandboxed programs of a person are the desktop's own), and rules like 'only Settings may ask' come later through a launcher the OS controls.

The services brick does not wait for this answer: it is built on the restrict-only rule.

1. Restrict only: an unsandboxed program is the person; an app's name can only take rights away
2. Also grant by app: design now a way for the OS to vouch for which app is calling (more work before services can ship)
3. Let us discuss it

Lean: 1

## Answer

- 2026-12-21T02:33Z option 1: Restrict only: an unsandboxed program is the person; an app's name can only take rights away; We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?

## Done when

- [x] The owner's answer recorded as a decision, in the spec for services and in the desktop's guarantees if it changes them

## Log

- 2026-12-19T08:15Z asked: When a service decides whether to answer a caller, may it trust an app's identity to grant something (for example: only the Settings app may change this), or only to restrict (a sandboxed app gets less than the person's own programs)?
  - Tested on our image: any program a person runs outside a sandbox can pass for any app of theirs, so a grant by app name is only as strong as the weakest unsandboxed program.
  - My lean: restrict only, for now.
  - It costs nothing today (every app is to be a sandboxed Flatpak and dev tools run in containers, so the only unsandboxed programs of a person are the desktop's own), and rules like 'only Settings may ask' come later through a launcher the OS controls.
  - The services brick does not wait for this answer: it is built on the restrict-only rule.
  - (1: Restrict only: an unsandboxed program is the person; an app's name can only take rights away; 2: Also grant by app: design now a way for the OS to vouch for which app is calling (more work before services can ship); 3: Let us discuss it)
- 2026-12-19T10:14Z Related, from T255's measurement:
  - what an unsandboxed program of a person can do to that person's next session today, tried on our image:
  - plant a D-Bus activation file that replaces the image's portal, a PipeWire configuration that runs a command at every session start, a unit drop-in in the runtime folder, and a per-user Flatpak override that widens any app.
  - Under the restrict-only rule these are accepted (such a program is the person); if the answer is that the OS must tell such programs apart, each of these is a place to close
- 2026-12-21T02:33Z answered: option 1 (Restrict only: an unsandboxed program is the person; an app's name can only take rights away); We will need to ensure that no unauthorized programs can run unsandboxed though.
  - Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?
- 2026-12-21T02:35Z Coordinator: the owner's answer recorded as D183 (restrict only), with the owner's condition as an open question (Q170) and a task of its own (T276: measure what can run outside a sandbox today, then propose).
  - The guarantees spec says so in its section 1; the services guide gets its line when T213 merges, and this task is closed then
- 2026-12-21T07:19Z checked: The owner's answer recorded as a decision, in the spec for services and in the desktop's guarantees if it changes them
- 2026-12-21T07:19Z Coordinator: the owner's answer is D183 (an app's name only restricts), in the services guide where a caller is first met and in spec 32; whether a program outside a sandbox must be signed stays open as Q170
- 2026-12-21T07:19Z done

---
id: D413
title: No program runs outside the sandbox except the system's own
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D438]
refines: [D183, D21]
specs:
  - specs/00-vision.md
  - specs/03-app-model.md
  - specs/32-guarantees-base-system.md
---

# D413: No program runs outside the sandbox except the system's own

On Rouge, a program that is not part of the system runs in a sandbox or does not run. Someone who downloads an AppImage or a plain executable file cannot start it.

**Status:** decided on 2026-12-23 by the owner. **It is not enforced yet:** today's development image starts such a program. How it is enforced is open ([Q170](../specs/open-questions.md), board task T276).

## The decision, in the owner's words

Answering a question about older apps (board task T346), one part of which was whether a downloaded program should be able to open windows the older way:

> "We won't allow any executable to run that isn't sandboxed, so this doesn't apply."

The same day, to the coordinator of the base system:

> "Just to make sure: is it correctly recorded that we don't allow any programs to run outside of the sandbox? (That isn't our own) Like if a user downloads an appimage or a binary, they can't run it pretty much."

On 2026-12-26, answering whether command-line tools without a sandbox may read and set the clipboard (board task T1008):

> "We WILL NOT allow programs outside of a sandbox. [...] We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access."

## The context

[D21](D021-flatpak.md) made every app that a person installs a Flatpak. That says how apps are installed; it does not stop a file that was downloaded some other way.

[D183](D183-an-apps-name-only-restricts.md) made the rule matter more. For a service of the system, a program outside a sandbox is the person and nothing more precise, so what may run there decides what the person's own rights are worth. The owner set a condition then, as a thought and not yet a rule: "We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?"

[D412](D412-vpn-apps-in-the-sandbox.md) applied it to VPN programs.

## What this settles

- **Which programs may run outside a sandbox:** the system's own. D183 had left open whether a program signed by someone else could be allowed too. It cannot.
- **Nothing is built for the others.** A downloaded program gets no display of the older kind, no exception and no "run anyway".
- **Command-line tools run in development environments.** What the system offers them is designed for a program inside an environment, never for one outside a sandbox. How they copy and paste is open (board task T1031).

## Options considered, and why

The owner stated this as a requirement; no list of options was put forward. The reason on record is the condition on D183: a program without a sandbox can do whatever the person can.

## What it costs

These are the coordinator's observations.

- Programs offered only as an AppImage or a plain download do not run on Rouge. They need a Flatpak, or a container.
- Installers of the kind that are pasted into a terminal work only inside a development environment.
- A developer's own builds run in a container, which is already where development happens on Rouge.
- A check on files does not cover everything. A script given to an interpreter that is part of the system starts no new file. What the rule means there is part of the open design.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md). The app model: [specs/03-app-model.md](../specs/03-app-model.md), section 1. The guarantees: [specs/32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), section 1.
- Open design: tracker Q170; board task T276.

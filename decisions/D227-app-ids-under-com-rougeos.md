---
id: D227
title: Our apps' ids live under com.rougeos, for now
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/kit-plan.md
  - specs/open-questions.md
---

# D227: Our apps' ids live under com.rougeos, for now

The ids of the apps we ship are written under the namespace `com.rougeos` (the Files app is `com.rougeos.Files`). The owner chose it "for now": it is the namespace until the owner says otherwise, and it is asked again before the first release.

- **Status:** decided, 2026-12-22, provisionally in the owner's own words.
- **Decided by:** the owner, answering task T528 in the Tasks app: "For now: com.rougeos".

## Context

Every app has an id in reverse-domain form. The prototypes were written under `io.rouge`, a placeholder that nobody had chosen.

On 2026-12-22 that id became load-bearing in three places at once:

- it is the app's name on the session bus, which is how a launch reaches an app that is already running (D225, task T486);
- it is the key of the app's permission ceiling in the base system (D190);
- the base system is to reserve the whole namespace, so that an app from another source cannot run under one of our ids (task T527, raised by the outside review of the launch code).

A namespace is a claim on a domain name, and once ids are in installed apps, in saved permissions and in people's data folders, changing the namespace is a migration. So the desktop's coordinator asked before the first app ships.

## Options considered

1. Keep `io.rouge`.
2. Another namespace, named by the owner.
3. Not decided yet: keep `io.rouge` as a placeholder and ask again before the first release.

## Decision and reasons

The owner chose the second option and named `com.rougeos`, with the words "For now".

No reason was given beyond the answer itself, and none is added here. "For now" is read by the coordinator as: use it everywhere from today, and do not treat it as final until the owner confirms it before the first release.

## What it costs

- Every place that names `io.rouge` changes: about 114 lines in 49 files on the day of the decision, in the framework's packages and docs, the prototypes, the base system's tests and two specs. The framework's part is one mechanical change, made after the branches in flight that carry ids have landed (the launch work, T486), so that it conflicts with none of them. The base system's part is its coordinator's.
- The error names an app answers with on the bus move with it (`com.rougeos.Launch.…`).
- A second change before the first release costs the same again. After the first release it is a migration of installed apps, permissions and data folders; that is why the question is asked again before then.

## What it does not decide

- Whether the namespace is final.
- The reserved-namespace rule itself, and where it is enforced: the base system's task T527, which takes the namespace as a parameter.
- The ids of development builds (the `.Devel` suffix) and of apps from other authors.

## Links

- Task T528 (the question and the answer), T527 (the reserved namespace), T486 and D225 (the id as a bus name), D190 (the permission ceiling).

---
id: T3152
title: Dev environments: allow zero host folders (100% isolated environments)
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T06:57Z
parent: T2937
---

## Goal

Allow creating and keeping a dev environment with zero shared host folders (a 100% isolated environment), removing the current requirement that every dev environment have at least one folder under ~/files.

The owner, 2027-01-01: "Unrelated: right now we require at least one folder in a dev env. I don't think that should be the case. There are use-cases for a 100% isolated env."

Coordinate OS + Apps:
- OS (os/services/environments/src/env/main.rs:488, sessions.rs:499, specs/43-dev-environments.md): accept folders: [] in Create and SetFolders; when an env has zero folders, start shells in the environment's own home directory and bind-mount zero host folders (and linked apps receive zero extra host folder mounts from that env).
- Apps (Settings + Terminal): allow creating an environment with 0 folders and removing the last folder in Settings (showing a clean empty/isolated state rather than blocking Save/Create); verify Terminal handles an environment with folders: [] cleanly.

## Done when

- [x] os/services/environments accepts folders: [] in Create and SetFolders, starts shells cleanly in the env's home dir with zero host folders mounted, and specs/43-dev-environments.md is updated
- [ ] Settings allows creating/editing an environment with 0 folders (and Terminal displays/runs it cleanly)
- [ ] Verified on both architectures with service + UI tests

## Log

- 2027-01-02T00:20Z started
- 2027-01-02T00:20Z An agent builds it: an environment can have no folder at all, and its terminal then starts in the environment's own home. Meant for image 46. It still shares the network, localhost included; the page will say so.
- 2027-01-02T01:23Z Service part committed on base/env-isolated with the env-watch commit merged in: empty folder list taken, --no-folder, EE59, List field takes_no_folder. Unit tests and clippy green, EE59 seen red without each repair; full environment test queued.
- 2027-01-02T02:23Z Full environment test on the merged state: two rows failed, both from the test itself (an old row that expected the empty list refused, and EE59 leaving a runtime installed); repaired and green when run again (EE42, EE45; EE59, EE40). Apps part left: Settings still asks for one folder.
- 2027-01-02T02:29Z Built and read: a dev environment can have no folder of the person's. Its shells start in the home inside it. It still shares the computer's network.
  - The environment tests pass on Arm with a real Podman; two rows that had to change were repeated by themselves.
  - It is in image 46's branch. The switch in Settings is with the apps coordinator.
- 2027-01-02T06:57Z checked: os/services/environments accepts folders: [] in Create and SetFolders, starts shells cleanly in the env's home dir with zero host folders mounted, and specs/43-dev-environments.md is updated
- 2027-01-02T06:57Z On main with images 46 and 47 (fa61d2fd1a): the system takes an environment with no folder, and the spec says what it is and that the network is shared.
  - Left: Settings offering it, which is with the apps coordinator, and a look at it in Terminal.

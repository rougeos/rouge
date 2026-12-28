---
id: D23
title: Agents reach the user's files, not their settings or apps
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D437]
specs:
  - specs/05-agent-runtime.md
  - specs/04-state-model.md
  - specs/03-app-model.md
---

# D23: Agents reach the user's files, not their settings or apps

By default an agent can read and change the user's files, but not the user's settings (`config`) or apps (`apps`). Access to those is given only by specific permissions.

**Status:** decided on 2026-12-10 by the owner. How strong the isolation is, the default network policy and how credentials are handled remain open (Q20 to Q22).

## Context

The founding brief gives agents "full access to the user folder", each in its own environment. Each user's folder then got its layout: `apps`, `config` and the user's own files, later grouped under `user` ([D25](D025-three-folders.md)). The question was what "the user folder" means for an agent (Q7). The owner: agents "get access to the user's folder, but not config or other apps by default", "unless specified with specific permissions."

## Options considered

- Agents reach the whole home folder: files, settings and app data.
- Agents reach the user's files only, with specific permissions for the rest.
- Agents reach only folders chosen per project. This remains available as a tightening option, not as the default.

## Why

No reason was recorded. The owner stated the rule.

## Costs and accepted consequences

From the agent-runtime design ([05-agent-runtime.md](../specs/05-agent-runtime.md)):

- The settings folder holds the keyring, network passwords and VPN credentials; app folders hold browser profiles, mail and signed-in sessions. With neither mounted, agents cannot use the user's SSH keys or app sessions unless given them. Each agent environment gets its own home and its own harness credentials.
- Extra access is an entry in the environment's policy file, naming a path, read-only or read-write, and when and by whom it was granted. The agent cannot write that file.
- Agents never reach the machine's shared config ([D30](D030-shared-config.md)).
- One proposed exception, still open: an agent running its own instance of an installed app would see that app's downloaded code, read-only, from the user's app storage in `config` (Q29).
- What it does not stop: an agent can read any of the user's files and send it to a server it can reach. Only scoping, review or network limits reduce that.

## Supersedes and superseded by

Nothing. It closed open question Q7. Apps follow the same rule ([D24](D024-app-access.md)).

## Where the detail lives

- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2 (mounts and specific permissions) and section 3 (threat model and safeguards).
- [04-state-model.md](../specs/04-state-model.md) section 9.2.
- [03-app-model.md](../specs/03-app-model.md) section 8 (agents and Flatpak apps, Q29).

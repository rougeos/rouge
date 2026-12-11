---
id: D111
title: Account cards are kept at machine level, readable before sign-in
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/proofs/file-plan.md
---

# D111: Account cards are kept at machine level, readable before sign-in

The machine keeps an "account card" for each user: their name, picture, language, keyboard layout and accessibility needs. The sign-in screen can read the cards before anyone signs in. They live inside the machine's encrypted area ([D110](D110-machine-area.md)).

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q54.

## Context

Each user's folder is encrypted and opens only when that user signs in ([D28](D028-verified-os-encrypted-users.md)). Everything about a user is in that folder, so before anyone signs in, the sign-in screen knows nothing about them. Without a copy kept outside the folders, after every restart the sign-in screen would show bare usernames, in the default language and keyboard layout, and could not start the screen reader for a user who needs it.

systemd-homed, the account service ([D114](D114-homed-behind-our-front-end.md)), already keeps such a copy outside each folder: its record of each user, and a folder of public items such as the picture. The proposal was to keep those copies, inside the machine's encrypted area so they are unreadable offline ([04-state-model.md](../specs/04-state-model.md) section 4.2).

The question put to the owner was: "Names, pictures, language and accessibility needs readable before sign-in. Recommended: yes."

## Options considered

1. **Keep the cards at machine level.** Recommended.
2. **Keep nothing outside the folders.** Signing in still works: the proof experiment showed that a user can sign in from their folder's image alone on the same machine ([proofs/file-plan.md](../specs/proofs/file-plan.md) step 1). But the sign-in screen shows bare usernames until each user signs in once, a blind user must press a shortcut after every restart, and demoting a signed-out administrator would need another place outside the folder.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the spec: the cards are small and hold only each user's own public details; without them the sign-in screen is worse for everyone and much worse for blind users.

## Costs and accepted consequences

- A second item at machine level beside shared config, where [D30](D030-shared-config.md) asked for as little as possible. It is a cache: rebuilt at each sign-in and deleted with the user.
- **The copy holds the user's password hash.** The proof found that homed's machine-side record contains it (`privileged.hashedPassword`). Inside the encrypted area it is unreadable offline. Not tested: whether homed still works if the hash is stripped from that copy.
- If the TPM refuses to open the machine area, the sign-in screen shows bare usernames until the first user signs in.
- The cards follow homed's formats while homed is the account service. If our own service replaces it (D114), the cards are ours to define.

## Supersedes and superseded by

Supersedes nothing. It refines [D30](D030-shared-config.md) and the part of [D31](D031-runtime-cache.md) that still stands, by adding one item to what the machine holds beyond the OS. It depends on [D110](D110-machine-area.md) for its protection.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 4.2 (the cards), section 7 cases H2, H5 and H6 (language, administrators, accessibility at the sign-in screen).
- [proofs/file-plan.md](../specs/proofs/file-plan.md) step 1: what homed keeps outside the folder.

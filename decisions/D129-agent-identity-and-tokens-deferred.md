---
id: D129
title: No separate GitHub identity for agents and no hardware tokens for now; the first keys are provisional
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/21-boot-integrity.md
---

# D129: No separate GitHub identity for agents and no hardware tokens for now; the first keys are provisional

For now, agents keep working under the owner's GitHub account, and no hardware security tokens are bought. The first signing keys are treated as provisional: they will be rotated later in the project, which is what the two-key arrangement of [D121](D121-signing-keys.md) is for.

**Status:** decided on 2026-12-11 by the owner. It answers question 18 of the signing design ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 12) with "not now", and puts off steps 1 and 3 of the owner's list in section 6.0.

## Context

The signing design proposed, as the first thing to do before a real key exists, that agents get their own GitHub identity with no admin rights, and that two hardware tokens be ordered for the offline keys. The reason given was a finding of the design work: the signing job is protected by an approval from the owner, but agents work with the owner's own GitHub token, and with that token an agent can give the approval through GitHub's API. The approval is then not a control against an agent, or against anyone who obtains that token.

The orchestrator put this to the owner as the most urgent of three requests.

## The decision, in the owner's words

"We don't need that for now. Like I said, we'll rotate keys later on in the process."

The orchestrator's reading, stated as a reading: "that" covers both parts of the request, the separate identity and ordering the tokens; and the keys made at the start are not meant to be the lasting ones.

## Options considered

1. **A separate identity for agents, and hardware tokens, before any real key.** The orchestrator's recommendation.
2. **Neither for now; rotate the keys later.** Chosen.

## Why

The owner's stated reason is that the keys will be rotated later, so the early setup does not need this protection yet. No other reason was given.

## Costs and accepted consequences

- Until agents have their own identity, the owner's approval of a signing run is a checkpoint, not a control: any agent using the owner's token could approve a run or read a secret that a workflow exposes. This was stated to the owner before the decision.
- A signature made with the first online key therefore proves less than the design intends. The first keys should be treated as possibly exposed, and nothing lasting should depend on them: rotate them before a release that people outside the project install.
- The offline key ([D125](D125-second-key-offline.md)) is made in software for now, not inside a token. Whether the later, lasting setup uses two tokens with three trusted keys or one copied key (question 12) is still open.
- Machines installed with the provisional keys will need the rotation path to work, or a reinstall. The rotation path is designed (section 6.5) and not yet tested on real firmware.

## Supersedes and superseded by

Supersedes nothing. It defers part of the proposal in [21-boot-integrity.md](../specs/21-boot-integrity.md) section 6; it does not change [D121](D121-signing-keys.md) or [D125](D125-second-key-offline.md).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 6.0 (the owner's steps), 6.4 (the signing job and what the approval protects), 6.5 (rotation) and section 12, question 18.

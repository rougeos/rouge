# Where some rules of AGENTS.md come from

The owner's words and the background behind rules that [AGENTS.md](../AGENTS.md) states, for those that have no page of their own. The rule itself is in AGENTS.md.

## How a task's text is written

The owner, 2026-12-21:

> "I see some tasks that have big blobs of text with no new lines. Can you update them so that they're more readable?"

And later that day:

> "I just need more newlines in the .md files."

## The Mac hardware work and other repositories

The Mac work's folder: the owner, 2026-12-21, answering T302 ([D193](../decisions/D193-the-mac-work-lives-in-this-repository.md), which has the whole answer and the one about the notes):

> "Yes, let's move to the folder you suggest."

Other repositories in the build, the owner, 2026-12-21:

> "As much as possible, I'd rather not depend on other repos for our build. We can vendor these changes if possible."

And:

> "As long as we make a note to update from time to time"

The Mac variant's kernel lives in a fork ([D195](../decisions/D195-the-mac-kernel-lives-in-a-fork-of-our-own.md)) because it differs from upstream by 55 MB.

The owner's words on changes that their own project should have are in [os/docs/upstream.md](../os/docs/upstream.md).

## agentcom

The owner, 2026-12-21:

> "we can maybe move agentcom [...] to tools/agentcom in this repo?"

It is a small Rust program with its own Cargo workspace, and the installed command is built from that folder.

## The size of AGENTS.md

One outside harness reads no more than the first 32 KB of the file. On 2026-12-22 it had 48,677 bytes. `os/tools/check-sources` fails when it is above 32,000.

## Other words that moved off AGENTS.md

| About | Where the words are |
| --- | --- |
| The structure of components (D94) | [D094](../decisions/D094-one-structure-for-every-component.md) |
| Controller hooks (D209) | [kit/docs/app-structure.md](../kit/docs/app-structure.md) |
| Localization from the first release (D95) | [D095](../decisions/D095-localization-from-the-first-release-our-own.md) |
| Design before verification (T295) | [kit/docs/design-rounds.md](../kit/docs/design-rounds.md) |
| The framework and the apps keep each other current | [kit/docs/changes.md](../kit/docs/changes.md) |
| The daily report | [coordinators.md](coordinators.md) |
| Keeping the Mac awake, building Chromium | [machines.md](machines.md) |

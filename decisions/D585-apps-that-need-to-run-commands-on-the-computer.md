---
id: D585
title: An app that is useless without running commands on the computer needs Developer Mode, and opens only when it is linked
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D420, D457]
specs:
  - specs/43-dev-environments.md
  - specs/03-app-model.md
---

# D585: Apps that ask to run commands on the computer

Some apps ask to start other programs on the computer, outside their sandbox. Rouge always refuses that. Such an app is now one of two kinds:

- **It works without.** It can be installed and opened by everybody. The App Store says that it asks for this and that some features may not work.
- **It needs it.** Without Developer Mode it cannot be installed: the App Store shows it in gray and says why. With Developer Mode on it can be installed, and it opens once the person has linked it to a dev environment, where its commands then run.

**Status:** decided on 2027-01-02 by the owner, on task T2980. Not built.

## The decision, in the owner's words

The owner chose the second of three options, "Block the 25 that are useless without it until they are linked, explain for the rest", and added:

> "I think we should add a flatpak attribute that flatport can add to mark as app as "I know it requires spawn, but it can still work without". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode."

## Context

165 of the 3,451 desktop apps on Flathub ask for this; they are 12 % of a month's installs there. Judged mostly from their code, 25 of them lose what they are for when it is refused (2 % of installs), 42 lose a part of it, and 22 an extra. 76 are rarely installed and were not judged. Eight were tried on a computer: without a link the code editor VS Code opens and edits, the terminal Konsole crashes, and the system monitor Mission Center ends with an error.

## Options considered

1. **Explain, never block.** This was the recommendation: nobody is locked out of an app that works.
2. **Block the 25 until they are linked, explain for the rest (chosen),** with a mark that a package can carry.
3. **Block all 165 until they are linked.**

## How the kind is told

- **A mark in the package** says that it works without: `host-commands-optional=true` in the section `[X-Sandbox-Permissions]` of its metadata ([D574](D574-a-neutral-name-for-the-permission-section.md)). It counts whatever source the app is from.
- **Flatport marks its own.** An app of Flatport that asks and has no mark needs Developer Mode.
- **Flathub's packages do not carry our mark.** For them, and for any other source, the system has a list of those that need it, which begins with the 25. An app that is not on the list is explained and not blocked.

The last point is the coordinator's reading of the two sentences of the answer taken together.

## What it costs, and what is accepted

- About two thirds of the 25 want to see or change the computer itself. They have to be linked to open, and will still not work, since a dev environment is not the computer.
- Only an administrator can turn on Developer Mode. Nobody else can use these apps before that.
- An installed app can come under the rule later, when Developer Mode is turned off or an update begins to ask. It stays installed with its data, and does not open until the rule is met.
- An error in the list keeps people from an app that works. The list has to be kept.

## Links

- [specs/43-dev-environments.md](../specs/43-dev-environments.md), section 3.
- [D420](D420-dev-mode-and-host-commands.md), Developer Mode; [D457](D457-a-linked-app-opens-in-its-environment.md), what a link gives.

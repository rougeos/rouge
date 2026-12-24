---
id: D164
title: The ChatGPT and Claude desktop apps run on Rouge; the project makes a Flatpak where the vendor has none
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
  - specs/03-app-model.md
---

# D164: The ChatGPT and Claude desktop apps run on Rouge; the project makes a Flatpak where the vendor has none

The ChatGPT and Claude desktop apps must run on Rouge. Where a vendor publishes no Flatpak of its app, the project makes one.

**Status:** decided on 2026-12-17 by the owner, as part of the future vision. Not designed or built ([Q160](../specs/open-questions.md)). The same message proposed, without deciding it, a fallback for apps that have no system-level menus ([Q161](../specs/open-questions.md)).

## The decision, in the owner's words

> "For the future vision: make sure the ChatGPT and Claude desktop apps run on rouge. If flatpaks don't exist for these, create some."

And, as a possibility:

> "We might also want to create a fallback system for apps that don't support system level menus (like on macOS). Maybe something declared in the flatpak that defines the menu and for each item maps it to a keyboard shortcut. On such apps, the OS would send the shortcut on click."

## The context

Apps on Rouge are Flatpaks, and the image has no package manager ([D021](D021-flatpak.md)). An app that its vendor ships only as a `.deb` or `.rpm` package cannot be installed as it comes.

What the two vendors ship for Linux, checked on the web on 2026-12-17:

- **Claude.** An official desktop app in beta since 2026-06-30, for Ubuntu and Debian on x64 and arm64, installed from the vendor's apt repository and updated through it. The vendor's notes say computer use and dictation are not available on Linux. Reviews describe it as an Electron app. No Flatpak from the vendor was found.
- **ChatGPT.** An official desktop app in preview since August 2026, as `.deb` packages for Ubuntu and Debian and `.rpm` packages for Fedora, on x64 and ARM64. No Flatpak from the vendor was found; users ask for one on the vendor's forum.

Unofficial packages of both exist (community wrappers around the web apps, among others). They are not what this decision is about: it names the vendors' own desktop apps.

## Options considered, and why

The owner stated this as a requirement for the future vision and gave no reason with it. No options were compared. It fits what is already in the vision: the catalog includes all of Flathub ([D124](D124-all-of-flathub.md)), and the OS names Claude Code and Codex among its agent harnesses.

## What it costs, and what is not known

The orchestrator's observations, none of them decided.

- **Redistribution.** Both apps are proprietary. Whether the project may publish a Flatpak that contains a vendor's binaries depends on each vendor's terms, which have not been read. Flatpak has a mechanism for this case: the package holds only a recipe, and the vendor's own file is downloaded from the vendor at install time (`extra-data`), so nothing of the vendor's is redistributed. Which of the two applies is to be checked per vendor, as was done for Nvidia's driver ([D156](D156-nvidia-files-in-published-images.md)).
- **Updates.** The vendors update their apps through apt and rpm repositories. A Flatpak made by the project has to follow each release, automatically, or users run old versions of apps that talk to fast-moving services.
- **The sandbox.** Both apps now include coding agents that read and change files and run programs. A Flatpak's sandbox limits exactly that, and Rouge has no host terminal by design: development happens in containers. How these apps' agents reach a project, and whether they do so through the OS's own agent manager, is a design question shared with that work.
- **Features missing on Linux.** The vendors' notes list computer use (both) and dictation (Claude) as not available on Linux. Whether Rouge's own interfaces for agents could give these apps what they lack there is not known.
- **Both architectures.** Both vendors publish x64 and arm64 builds, which matches Rouge's two targets.
- **Menus.** Rouge has a global menu bar ([D080](D080-a-global-menu-bar-and-a-dock.md), [D151](D151-global-menus.md)). Whether these two apps export their menus to one on Linux has not been checked; apps that do not are the case the owner's proposed fallback is for (Q161).

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- The app model: [specs/03-app-model.md](../specs/03-app-model.md).
- Open design: tracker Q160 (the two apps) and Q161 (the menu fallback, which continues Q149 (e)); board tasks T082 and T083.

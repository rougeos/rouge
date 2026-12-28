---
id: D470
title: Using folders on a server comes first; serving folders and company accounts come later
status: decided
date: 2026-12-28
decided_by: lead-coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D169]
specs:
  - specs/00-vision.md
---

# D470: What the first version of folders on a server does not do

The first version lets a person use folders that lie on a NAS or on another computer. Two things come later, each as a step of its own: opening folders of a Rouge computer from other computers, and signing in to storage with a company account.

**Status:** decided on 2026-12-28 by the lead coordinator, who has the owner's authority, on the recommendation of the base system's coordinator (task T104). Nothing of this is built. The design has been tried in a virtual machine against a test server, and with no real NAS yet.

## Context

[D169](D169-great-built-in-smb.md) asks for support of shared storage that is good enough to edit a film directly from a NAS. A NAS is a small server with disks that stands in the network. SMB is the language that such servers, Windows, macOS and Linux speak to share folders.

D169 left two points to be asked:

- **Does Rouge also serve folders?** A film lies on a Rouge desktop computer, and its owner wants to open it from a laptop, whether that runs Rouge, macOS or Windows.
- **Does it sign in with a company account?** In a studio with 40 people, a company server knows everybody (Active Directory, for instance). They sign in once in the morning, and the storage opens by itself.

Either could have been a part of the first version.

## The options

**Opening folders of this computer from other computers**

1. **From the first version.** The laptop opens the film. The computer then runs a server that others in the network can reach. It has to be built and to pass a security review of its own, and the first version waits for that.
2. **Later** (chosen). Until then, the film goes onto a NAS or an external disk first.
3. **Never.** There is no such server to protect. But Windows and macOS can both do this, and people who come from there would miss it.

**Signing in with a company account**

1. **Now.** Such a studio could use its storage from the start. It needs a company server to test against and a security review of its own, and other parts wait for it.
2. **Later, as a step of its own** (chosen). Storage that takes only company accounts stays closed to Rouge until then. Storage that knows a name and a password itself works from the first version.

## Why

The lead coordinator's words, on 2026-12-28:

- On serving folders: "Client-side NAS/Mac/Windows folder access is the core brick to nail first; running a network-reachable file server on Rouge deserves its own dedicated security review later."
- On company accounts: later, "as its own step (leaving room in the design)". "Reconnect-after-restart, nearby server discovery, and whole-project-folder selection are far higher value right now and shouldn't wait on AD." AD is Active Directory, a company server for accounts.

## Costs and consequences accepted

- Two computers at home need a NAS or a disk between them.
- Studios whose storage takes only company accounts cannot use it from Rouge until that step is built.
- The design leaves room for both, so that neither needs a new beginning. No date is set for either, and the work has not been estimated.

## Not decided here

- Which NAS is bought for the test lab. That is the owner's.
- Whether a backup to a NAS uses the same way ([specs/20-backup.md](../specs/20-backup.md)).

## Links

- [D169](D169-great-built-in-smb.md): the goal
- [specs/00-vision.md](../specs/00-vision.md), "Shared storage"
- [specs/16-files-app.md](../specs/16-files-app.md): how Files shows a folder on a server
- [specs/open-questions.md](../specs/open-questions.md), Q164: what is still open
- Task T104

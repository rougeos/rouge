---
id: T363
title: Kernel 7.4
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T23:33Z
---

## Goal

The image's kernel moves from 7.3.8 to 7.4.

The owner, 2026-12-21: 'Also, Linux 7.4 was released I believed? Can you look into upgrading, and also, check with the mac coordinator to do the same? (I believe it includes some better support for M4 among other things).'

Checked the same day in the kernel's own repository: the tag v7.4 exists (released 2026-12-20); there is no 7.4.1 yet; the 7.3 series is at 7.3.10 and ours is at 7.3.8.

What has to hold before it lands: our kernel builds on both architectures with our configuration and the freedesktop-sdk scripts, the signing kit still rebuilds the boot image bit for bit, the Nvidia modules build against it, the 16K-pages variant builds, every test of a full run passes, and the lab PC starts on it with its graphics card.

If 7.4 is stopped by something outside our hands (the Nvidia modules, say), the fallback is 7.3.10, and the task says what stopped it.

## Done when

- [ ] linux.bst pins v7.4 and a full run on its branch is green on both architectures, the Nvidia image and the 16K-pages variant included
- [ ] What 7.4 changed for us is written down: configuration options that appeared or went, anything our scripts or tests had to change
- [ ] The lab PC is started on the image and its graphics, sleep and update are checked by the coordinator
- [ ] The Mac coordinator has said what moving its fork to 7.4 takes, and it is a task of its own on the board

## Log

- 2026-12-21T23:28Z started
- 2026-12-21T23:29Z Branch base/kernel-74 pushed: linux.bst and nvidia/kernel-modules.bst moved to v7.4 (tag commit 87b69755); pages16k includes linux.bst, no ref of its own; docs example updated. Full run started.
- 2026-12-21T23:30Z Full base run 50925486778 started on ea4c9e2b
- 2026-12-21T23:33Z Coordinator: the task is handed to a new agent on the larger model (the owner lifted the model limit); the first agent was stopped after its push. The branch and its run 50925486778 are kept. One fault of the first commit to put right: the comment in linux.bst now says the configuration was checked against 7.4, and it was not

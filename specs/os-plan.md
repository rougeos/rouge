# The OS part's plan, in order

**Status: the working plan of the OS coordinator, set on 2026-12-18 after the owner's direction below. It is an order of work, not a set of decisions; it changes as bricks land. The board (`tasks/`) holds each item's state.**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on). Things like the search index can wait, and can even be part of the DE layer rather than the core OS layer." And: "Let's make sure we have a clear plan that is properly prioritized and that we act on. I feel like you've gotten lost in the weeds a little bit."

The owner, later the same day, on what the OS coordinator is for: "Your goal as the OS coordinator is to deliver a rock-solid core OS for other agents/coordinators to: build a DE on; build hardware support on; build Apple ecosystem integration services on. So that's what you need to have in mind: how to deliver the core OS + delivery mechanism + security fundations for everything else."

So the OS part delivers three things, the core OS, the delivery mechanism and the security foundations, to three kinds of builders:

| Who builds on it | What they need from the OS part | Brick |
| --- | --- | --- |
| The desktop | A session to run in; our OS on their Macs in a VM; a quick loop to try a build; the desktop as an image element | 1, 2, 3 |
| Hardware support (Macs first) | A way to make a hardware variant of the image; a way to install on a machine | 4, 6 |
| Apple ecosystem integration services, and any other team's services | A way to add a service, with the hardening, the place for state and secrets, and the caller check built in; containers | 5, 7 |

So one test decides what the OS part works on next: **does it unblock someone building on top of the image?** Work that only makes an existing brick better waits, unless it loses data or breaks a boot.

## What stands today

Built, on `main`, tested in every build and checked on the lab desktop: the image built from source on both architectures; start-up under a signed kernel image; updates and going back; accounts with one encrypted folder per user, sized and stress-tested; Flatpak apps per user from Flathub; compressed memory; the Nvidia image; a test compositor drawing on the lab desktop's Nvidia card.

Missing for others to build on: there is no session for a desktop to run in, no desktop in any image, no quick way to try a desktop build on our OS, no VM with a screen on the Macs the desktop is developed on, and no written way to add a machine family's hardware support.

## The bricks, in order

| # | Brick | Why it is a brick | Task | State |
| --- | --- | --- | --- | --- |
| 1 | A signed-in user's graphical session: logind session, the user's services, one named unit for the compositor, running as the user | The desktop needs a place to run; today only root's test tool starts a compositor | T208 | **in place** (2026-12-19), in the TEST image: [34-session.md](34-session.md); proven in VMs on both architectures, with the dev account, and on the lab desktop with Nvidia from a plain start of `main`'s image (the device nodes are made by a rule since T234), where the desktop's own compositor also ran as the session's unit on 2026-12-19. The ten points the desktop's coordinator reported after running under it are fixed or written into the contract (T237): the session's target is active only while a compositor is ready, a stop asked for ends the unit clean and leaves no socket, a compositor that fails on its first start ends the session once |
| 2 | Our OS in a VM on an Apple Silicon Mac, with a screen | The desktop is developed on Macs; it cannot be tried on our OS there today | T209 | **in place** (2026-12-18): `os/tools/mac-vm`, [os/docs/mac-vm.md](../os/docs/mac-vm.md); a login in about 14 s, SSH in about 16 s, software rendering; UTM steps written, not tried |
| 2b | A dev image: reachable over SSH from the first start with a key given when the disk is made, a user already signed in (owner, 2026-12-18: "We'll also need dev variants of our images, with maybe built-in ssh access from baked-in public keys so that we can connect agents right away + a preconfigured user and other things like that.") | Every agent and person who works on a running image: the desktop's quick loop, the hardware work, the lab | T216 | **in place** (2026-12-19): the TEST image is the dev image, [os/docs/dev-image.md](../os/docs/dev-image.md); the key travels on the disk; checked on the lab desktop |
| 3 | A quick loop for trying a desktop build on a running machine, then the desktop as an image element | Without the first, every try costs a 45-minute image build; the second is "the DE on our OS" | T210, with kit's T074 | in work. Node 26 is an element of the TEST/dev image, built from source, with the Noto fonts (T231, 2026-12-19; the desktop's shell and apps run on Node and freedesktop-sdk has none): about 85 minutes to build once, then restored from a cache entry of its own in half a minute ([os/docs/node.md](../os/docs/node.md)); the crate source for the desktop's element is in place (T221); the quick loop is `rouge-session start dev` with a drop-in, to be written up once the desktop has repeated its first run under it The desktop's own compositor is an element of the TEST/dev image since 2026-12-19 (`rouge/compositor.bst`, built from the repository at a pinned commit; started by nothing yet, and in no product image: lint checks); choosing it in the session tool is the desktop's stage two, in work on top of T237. |
| 4 | Hardware variants: a written, working way to add a machine family's kernel, drivers and firmware | What the Mac hardware work builds on | T211, T243 | Apple Silicon first (the M5 MacBook Air; a separate project with its own coordinator); its coordinator answered on 2026-12-18 and asked for, in order: our aarch64 image proven under a 16 KiB page kernel (done: it works unchanged, so there is one aarch64 image and Apple Silicon is a hardware variant, D176, spec 36), an aarch64 dev disk it can start under its own kernel (done: `os/tools/swap-kernel` with `os/tools/kernel-check` and the guide `os/docs/another-kernel.md`, which that project now runs itself; its kernels were started in our image three times), then this guide to adding a variant as elements (done, stage one: D177, [os/docs/hardware-variant.md](../os/docs/hardware-variant.md); the build option `variant`, a check of what a variant may touch, and a worked example, our kernel at 16 KiB pages, built, sealed and started under a Mac's hypervisor on 2026-12-19). Next: that project's own kernel as an element, which waits on two of the owner's seven questions in T243 (public sources; who owns and merges the variant folders); a machine without a TPM or UEFI Secure Boot needs seams of ours, each to be designed with that project |
| 5 | Services on the OS: how another team adds one (element, hardened unit, state and secrets, who is calling, tests, review) with a skeleton | What the Apple ecosystem services and the desktop's helpers build on; the security foundations in a form others can use | T213 | in work (2026-12-19): the form is chosen from a proposal with tests (a guide, one small crate for "who is calling", a skeleton service to copy; no new daemon); the skeleton is being built, then both outside readings. Built on the rule that an app's name can only restrict, never grant, which is with the owner as a question (T249) |
| 6 | Delivery: from a published image to an installed, updating machine, for people who are not us; the tags a machine follows | The delivery mechanism, beyond our own lab | T214 | after 4's answer |
| 7 | Containers built in: rootless Podman that real images run on, tested in every build (owner, 2026-12-18: "we're going to need robust, builtin container support. Probably through podman? We can discuss the details.") | Dev environments (no terminal on the main system), other teams' services, agents later | T215 | design with the owner first; one small part can start at once: subordinate ID ranges per account |
| 8 | What the desktop's renderer needs from the Nvidia driver (T129: wgpu on OpenGL finds no adapter) | The desktop on the lab desktop's card | T129 | after 3's list says it matters |
| 9 | App delivery: one shared copy of the app framework for first-party apps as small Flatpaks, from a signed source of ours | The apps (their own coordinator, to come) need a way to ship; until then they run from the image's copy in the dev image | T245 | Queued behind the bricks in flight. Asked for by the desktop's packaging proposal (its task T244); the form (a whole runtime of ours, or the framework as an extension over the stock platform) is chosen from measurements, and the source, the signing and the name go to the owner as a proposal |

Bricks 1, 2 and 2b do not depend on each other and run side by side; 2's tool and the lab's tools move to 2b's image when it lands. Brick 3 starts when brick 1's session exists.

## The three things delivered, and where each stands

- **Core OS.** Stands: build from source on both architectures, start-up, accounts and their encrypted folders, Flatpak apps, memory, graphics drivers. Missing: the session (brick 1).
- **Delivery mechanism.** Stands: every commit of `main` builds, is tested and is published; a machine updates through bootc and can go back; updates download only what changed. Missing: a quick loop for work in progress (brick 3), installing on a machine that is not the lab's (brick 6), hardware variants as a documented path (brick 4), release keys (the owner's, when a first release is near).
- **Security foundations.** Stands: a signed and measured start-up (with TEST keys), one encrypted folder per user, the Flatpak sandbox with our file policy, hardened units for our own services, outside review of privileged code. Missing: these in a form another team can use without us (brick 5), and the owner's choice on app permissions beyond files (T091, in the inbox).

## Parked, and why

- **File index (T144).** Built and tested on its branch, both outside reviews closed. Not merged: the owner's words above; it will probably live in the desktop layer.
- **"Who holds this?" (T113).** The owner, 2026-12-18: "I don't think I said we needed a whole dedicated service for that. This was more of a guiding principles for OS dialogs (like deleting a file in the files app)." The coordinator had turned the principle (D88) into a privileged service that any local process can reach, and three review rounds went into hardening a surface the principle does not need. Kept on its branch; to be reworked as a library that a system app runs with the user's own rights, probably in the desktop layer. Its caller check and its rule from a process to an app are the part worth keeping: they go into brick 5 as a library (T198 is folded into it).
- **Later, in this order when the bricks stand:** what the status items need from the base system (T197), the account storage hardening pass (T178, before a first release), swap on disk and hibernation (T086), the sleep rules (T090), localization (T172), a machine that crashes at every start (T054), SMB (T104), stress-test agents (T072).

## Faults found on the way

- **Credentials on the boot partition (T218).** Found by the dev image work (2b): every image, the product included, applies TPM-sealed credentials left on the EFI system partition, with no tie to the measured start-up state. Anything that once had root on a machine can therefore leave settings that are applied at every start, past the reset an immutable image gives. The fix is an allowlist in our own elements; it follows 2b, by the same hands, and goes to both outside review harnesses.

- **Builds an hour slower since a plugin was declared (T228).** The key of one cache family moved; fixed on 2026-12-19, to confirm on the next run on `main`.
- **On Nvidia a user's session could not start (T234): fixed.** Nvidia's device nodes were not made at start and a user cannot make them. A udev rule of ours now makes them when the driver loads (spec 28 section 10.3). Open: the nodes are open to every local user, Nvidia's default; narrowing it is a later piece of the security foundations.
- **The lab's update tool cut the power of a running machine (T235).** It took a changed SSH host key for a machine that does not answer.
- **A second sign-in refused (T227): fixed.** Seen once on 2026-12-18: the account service refused a sign-in for 1 MiB "not set aside". It was a race in the check, not missing space: a superblock copy still waiting to be written back was counted as a hole. No lock-out: a retry signed in. The check now tells holes from pending bytes and writes back before it decides; read by two outside harnesses, twice. Left for later, neither from this change: a redundant walk of the image before the mount, and a snapshot or reflink copy of an open image, which is only warned about.

## Beside the plan, asked by the owner as not on the critical path

- **A full-resolution picture early in start-up (T217).** The owner, 2026-12-18: "it would be nice to have full resolution video earlier on than most PCs do. macOS on macs is able to display a full resolution Apple Logo very early in the boot process. Let's investigate what we can do." The study is done: [35-early-picture.md](35-early-picture.md). In short, the firmware already gives the screen's own resolution on a normal PC; a picture inside our signed kernel image can be on screen before the kernel starts; our kernel's text console erases it at 0.75 s (one kernel option and three arguments fix that); and Nvidia's driver blanks the screen when it loads, which no option avoids, so there the aim is a short gap, closed by the compositor's first frame. What to build waits for the owner.

## Kept running, small

The weekly reviews of performance and of the repository's organization, the board watch, and answers to the desktop coordinator.

## How this plan is kept

The coordinator changes this file when a brick lands or the order changes, in the same change as the board. A new piece of OS work is placed in this order before it starts; if it is not a brick and loses no data, it goes under "later".

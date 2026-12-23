---
id: D155
title: A user's folder is never larger than the disk space set aside for it
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D404]
specs:
  - specs/31-folders-and-free-space.md
  - specs/26-account-service.md
---

# D155: A user's folder is never larger than the disk space set aside for it

While a user's folder is open, the file system inside it is never larger than the space already set aside for it on the disk. The account service sets that space aside at sign-in, changes the folder's size while it is open, and gives back what was not used at sign-out. When there is no room left, an application gets an ordinary "disk full" error at the moment it writes; nothing is accepted and then lost.

**Status:** decided on 2026-12-16 by the owner ("Let's go with A."). Built: in the account service on `main` since 2026-12-18 (task T050), with the differences from the design study listed under "As built" below.

## Context

Each user's folder is one encrypted image file (LUKS2, with btrfs inside) on a partition that the OS, its updates and all users share ([D101](D101-disk-layout.md), [D134](D134-own-account-service.md)). The image was sparse: it claimed the size of the whole partition and took real space only as it filled. That shares free space with no size to choose, but every folder then believes the whole disk is its own.

On 2026-12-16 a test of the account service showed what that costs. On a full partition, a write into an open folder was accepted and reported as successful, then lost a few seconds later when the data could not reach the disk; the folder turned read-only; the folder's own free-space figure still showed 3.4 GB free. The service was changed to report the loss at sign-out, but nothing prevented it. A product whose first promise is that the user's work is not lost cannot ship that.

The study, its six experiments and their raw outputs are in [31-folders-and-free-space.md](../specs/31-folders-and-free-space.md).

## Options considered

| Option | When the disk fills | Free space shared | Why not, or why |
| --- | --- | --- | --- |
| **A. The folder is sized to space really set aside for it, and resized by the service** (chosen; option 4(a) in the study) | "Disk full" at the write; nothing lost | Yes, divided between the signed-in users | Chosen |
| B. Fixed-size folders, always fully set aside | Same | No | Simplest and safe, but gives up shared free space |
| C. Sparse images as before, plus a reserve and warnings | The loss still happens, less often | Yes | Does not remove the loss |
| Per-file encryption in btrfs, with no image at all | One file system, so the write fails at once | Yes | Not in any kernel we can ship; see below |
| A kernel change so that the folder's file system looks through to the disk | Correct reporting is possible; refusing writes correctly is not, without setting space aside | Yes | See below |

Before deciding, the owner asked three questions, and the answers are part of the reasoning:

- **Is an encrypted image with a file system inside a common design?** It is an established one (it is systemd-homed's default), but modern consumer systems encrypt each file inside one file system instead, which is why they have one true free-space figure. btrfs cannot do that yet.
- **Could we patch btrfs to encrypt each file?** Checked on 2026-12-16 ([31](../specs/31-folders-and-free-space.md) section 5a): the patches are unmerged, their on-disk format is still changing, a disk written with them cannot be mounted by a standard kernel, and with them a user's key stays in memory while any of their files is open. Not for users' data now.
- **Could we patch only the code that reports free space?** That would correct the figure but not the loss: a write is accepted from the folder's own bookkeeping, not from the reported figure. Making the acceptance correct needs the space to be claimed on the real disk when the write is accepted, which is what option A does from outside the kernel.

## Why this option

The owner chose A after those answers and did not state further reasons. The reasons below are the orchestrator's recommendation, which the owner accepted:

- **It removes the loss by construction** instead of making it rarer: the folder cannot accept more than exists for it.
- **It keeps shared free space** (D101): nobody chooses a size, and space returns to the pool at sign-out.
- **It needs no kernel patch** and no change to the disk layout or the encryption. It uses two standard features: setting space aside in a file, and resizing a btrfs file system while it is in use.
- **Evidence, measured on the build machine** (kernel 7.2): a fully set-aside image lost nothing over five rounds of heavy writing with the partition's data and metadata space both exhausted; a folder limited to its set-aside space returned "no space" at the write with no kernel error; growing took milliseconds; setting aside 16 GiB took 58 ms.
- **systemd-homed makes the same choice** for the same reason (verified from its documentation and source). The space leak seen when we ran homed came from setting space aside in one large piece; in 1 MiB pieces nothing leaked over ten cycles. (Understood better on 2026-12-18, experiment E7 in spec 31: the leak is not about the size of the piece. btrfs keeps a disk extent whole while any part of it is still in use, so freeing part of an extent frees nothing; pieces of any size leak nothing as long as the image is only ever freed at a piece's boundary.)

## What was decided, as it was explained to the owner

- **At sign-in** the service sets aside the folder's current size plus the free space of the disk above a system reserve, and tells the folder that size. With one user signed in, the free space the folder reports is then the disk's real free space, for applications and for the file manager alike.
- **While the folder is open** nobody else can take that space. When the folder is full, the write fails with "disk full".
- **At sign-out** the service gives back everything that was not used.
- **With several users signed in at once** the service divides the free space between them and divides it again when someone signs in or out. Each sees the part guaranteed to them.
- **A system reserve** is never given to folders; it is for system updates and for the file system's own needs.

The study recommended growing a folder in small steps as it fills. Handing out all the free space at sign-in, so that applications see the true figure, was the orchestrator's addition when the owner asked how users get accurate values. It is untested, and the build may show that a mix is needed.

## Costs and consequences accepted

- **More code in the account service:** setting aside, resizing, dividing between users, giving back, and checks that an image is never shared or snapshotted from outside.
- **Sign-out can take longer** when a folder must be shrunk: 10 seconds in one test that moved about 2 GiB. It needs a time limit.
- **Space held by a signed-in user is not available to others** (another user signing in, a system update needing more than the reserve) until the service takes it back. Taking back empty space took 0.04 s in a test.
- **Discard is off inside an open folder,** so space freed while signed in returns to the disk at sign-out or at a resize, not at once.
- **The images' subvolume must never be snapshotted** and the images never copied by reference: either breaks the guarantee (measured).
- **Not verified:** that btrfs never needs new space for a write into set-aside space (five rounds is evidence, not proof); timings on real hardware, on an aged disk and above 64 GiB; dividing space between two signed-in users, which is not built.
- The report at sign-out that data may have been lost ([26](../specs/26-account-service.md) section 6.6) stays, as a backstop for real device errors.

## As built (2026-12-18)

The decision is unchanged. The way it is carried out differs from the study in [31](../specs/31-folders-and-free-space.md) in these points, each chosen by the OS coordinator during review; the detail is in [26](../specs/26-account-service.md) section 10.

- **No trim at sign-out.** The study gave space back at sign-out with a trim. Six independent reviews of the code kept finding ways for a trim, or the repair after a close that failed part-way, to leave an open folder with holes inside its file system, which is the loss this decision exists to prevent. The trim was removed: space goes back only through shrinking the folder and freeing the image beyond its new end, and the encrypted mapping passes no discard at all. Measured cost in one case (write 4 GiB, delete 3 GiB, sign out): the closed folder keeps 1957 MiB on disk instead of 1116, about 840 MiB more, until its next sign-in. Whether a safe trim (after the folder is fully closed, on a mount only the service has) is built is with the owner (task T050's question of 2026-12-18).
- **A sign-out never forces its own work.** If a step of the service's own on the folder, its flush included, has not ended 120 s after the sign-out began, the sign-out fails and says so, the folder stays open and consistent, and it can be asked again. The one case where the service goes on regardless is a folder that something outside the user's session still holds: the key is then taken out of the kernel in bounded time, and what the flush had not written is reported as possibly lost.
- **What the guarantee assumes** is written down (spec 26 section 10, "What is assumed"): only the service resizes or trims a user's file system; no program of the service outlives it; an outer disk that returns errors is reported, not survived.
- **Checked by experiment, not proven:** with the disk around a folder filled until it refused new files, every write the folder accepted was read back identical after a remount (kernel 7.2, one workload). Enforced headroom for the outer file system's own bookkeeping is not built.
- **Dividing free space between people signed in at once** is built in a first form (equal shares, rebalanced every 5 s and at each sign-in, sign-out and account creation).

- **Space is set aside in 64 MiB pieces, and freed only at their boundaries** (changed on 2026-12-18, task T188). The first build used 1 MiB pieces. On the lab machine's 1 TB disk that was about 965,000 calls: signing in took 12.7 s, and the bookkeeping for a million pieces took 2 GiB out of the system's reserve. With 64 MiB pieces the same step takes a fraction of a second; a closed folder keeps at most 63 MiB beyond its file system.

Left for a hardening pass before the first release: the items the sixth review listed and this round did not take (task list in T050's log).

## Refined on 2026-12-21: an update asks for its room (T262)

The decision said that updates draw on the reserve and that, if more is needed, the service can shrink open folders. The first half did not hold: the updater refuses to start unless the whole compressed image fits in the free space, and the reserve is fixed (4 GiB at most) while the image grows. Seen on a 16 GiB disk with someone signed in: refused in 1.3 s, 2.0 GB available against 2.1 GB required.

So the second half was built. The system's one update command, `rouge-update`, asks the account service for the room the update needs; the service takes it back from the folders of the people signed in, leaving each its headroom, and holds it until the command ends. The reserve keeps its size and its purpose (the partition's bookkeeping, and the room a small update needs without touching anyone's folder); it is no longer the limit on an image's size.

Accepted with it: while an update is written, the people signed in see less free space in their folders, and get it back when the command ends; a person whose files leave too little is told so and the update waits; an update started with the updater's own commands does not ask and is refused as before, which is why nobody is given those commands. The detail is in [31](../specs/31-folders-and-free-space.md) ("An update asks for its room").

## Refined on 2026-12-23: the resizing made cheap, and out of the sign-out (D404)

The owner asked what the resizing costs and whether a limit by number could replace it. Measured on used folders, a sign-out's shrink took up to 10 s and wrote up to 12 GiB at 100 GiB. The owner kept this rule, chose three changes that make the resizing cheap, asked that giving space back no longer delay the sign-out, and asked that the limit-by-quota design keep being tested in the background. The record is [D404](D404-a-folders-shrink-is-made-cheap-and-leaves-the-sign-out.md).

## Supersedes

Nothing as a record. It replaces the layout chosen in [26](../specs/26-account-service.md) section 10 (sparse images with discard), which was a choice of that spec and not a numbered decision, and it settles tracker item Q121.

## Links

- [31-folders-and-free-space.md](../specs/31-folders-and-free-space.md): the study, the experiments, the build and test order, and the state of btrfs per-file encryption.
- [26-account-service.md](../specs/26-account-service.md): the account service.
- [D101](D101-disk-layout.md): one partition whose free space is shared.

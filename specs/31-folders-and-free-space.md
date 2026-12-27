# When the disk fills: how users' encrypted folders should use the shared partition (Q121)

**Status: decided on 2026-12-16 ([D155](../decisions/D155-folders-sized-to-set-aside-space.md)): option 4(a), with one change.** The owner chose it as explained to them: at sign-in the folder is given all the free space above the system reserve (so that the free space it reports is the disk's real figure), not grown in small steps; the steps remain the way space freed elsewhere reaches an open folder. Not built yet. The rest of this file is the design study of 2026-12-16 as written for that choice. Every claim is marked **verified** (with its source or the experiment that shows it), **recalled** (from memory, not checked) or **inferred** (reasoned, not tested). The experiments' scripts and raw outputs are in [experiments/31-disk-full](experiments/31-disk-full/) (`e1` to `e6`, `lib.sh`).

## The short answer

**The rule to adopt:** while a folder is open, every byte its file system can use is already allocated on the partition. The folder's file system is never bigger than what has been set aside for it. Then a full partition can never reach inside an open folder. When the folder itself is full, an application gets an ordinary "disk full" error from `write()`, at the moment it writes. Nothing is accepted and then lost.

**How we keep the rule and still share free space (D101).** Each folder's file system has a size that the account service changes while the folder is open:

- **At sign-in**, the service sets space aside for the folder's file system: its current size, plus a share of the partition's free space. It does this in pieces that never cross a multiple of 64 MiB of the image, and gives space back only from such a multiple (since T188, E7; 1 MiB pieces before).
- **While the user works**, the service grows the folder in steps as it fills: it sets the space aside first, then grows the file system online.
- **At sign-out**, the service shrinks the folder within a time limit and gives back the image beyond its new end. (The design study also trimmed it; removed after the fifth review, spec 26 section 10, "The cut", rule 1.)
- **A reserve** of the partition is never handed to folders. It is kept for system updates and for the partition's own bookkeeping.

The low-space warnings come from the same numbers. Because the folder's own free space is now true, the free space that `df` and applications see inside the folder is true as well.

This is what systemd-homed does by default (no discard while open, space set aside at activation, shrink-and-grow resizing, weighted sharing between users), with two changes:

- **Space is set aside in aligned pieces, and given back only from their boundaries.** Doing it in one large piece, then punching holes through it, is what leaked about 256 MiB per sign-in on btrfs (E6, E7).
- **The folder's file system size changes,** not the image's.

**Why not the cheaper options.** A reserve or quotas on top of sparse images do not prevent the silent loss. They only make it rarer: the folder's file system still believes it has the whole partition. Fixed-size folders, fully allocated, are safe and simplest, but they give up shared free space (D101).

**The two facts that drive this:**

1. **A fully allocated image never failed a write, even with the partition completely full.** Measured with both the data and the metadata space of the partition exhausted (experiment E2): five rounds of 1.2 GB churn, 3,000 small files and a snapshot inside the folder. The outer partition showed 0 errors, no write was lost and the folder's scrub found no errors. A sparse image in the same situation lost the write silently (E1).
2. **The leak that made homed's model look unusable comes from punching holes through large extents.** Ten sign-in/sign-out cycles writing 8 MiB each, with a trim at sign-out:
   - One `fallocate` call: the partition lost 2,577 MiB.
   - 1 MiB pieces: it lost nothing (used space tracked the image within 6 MiB).
   - Setting aside 16 GiB in 1 MiB pieces took 58 ms (E5, E6).
   - **Corrected by E7 (T188, 2026-12-18):** 1 MiB pieces cost one call per MiB, 12.7 s for 1 TB (11.3 s on the lab machine's 944 GiB). What leaks is any extent a punch cuts through (btrfs keeps a disk extent whole while part of it is referenced), so pieces of 64 MiB that never cross a multiple of 64 MiB, with the image punched only from such a multiple, leak nothing and take 0.22 s for 1 TB. That is what is built.

## 1. The problem, reproduced

**E1, verified** (`e1-sparse-loss.sh`, `e1.out`). The setup:

- A 4 GiB btrfs partition, with a sparse NOCOW image on it.
- dm-crypt and an inner btrfs (`compress=zstd:1,discard=async`) on top, as the service does.
- 100 MiB written and synced, then the partition filled.

The sequence:

1. A 200 MiB write returned 0.
2. The folder's `df` still said 3,467 MiB available.
3. The kernel logged `critical space allocation error, dev loop1`.
4. `syncfs` returned EIO and the folder's file system turned read-only.
5. The unmount returned 0.
6. At the next mount the 200 MiB file was gone and the 100 MiB file was intact.

This matches spec 26 section 6.6. In mechanism, here is what happens:

- The inner btrfs reserves space against its own size, which is the whole partition. So it accepts the write.
- The write reaches the image file only at the next commit (up to 30 s later). The loop device then cannot get a block from the partition, and the commit is aborted.

**The core issue is overcommit, not fullness.** The folder's file system promises space that nobody has set aside. Any option that leaves that promise in place can only make the loss rarer.

## 2. The options

### Option 1: sparse as today, plus a reserve and early warnings

**What it protects.**
- **A reserve file** (a preallocated file the service deletes or shrinks when needed) or **a quota on the images' subvolume** protects the system: updates, the machine area and the service itself.
- **A per-image size cap below the partition size** keeps one folder from taking everything.

**What it does not protect: an open folder's writes.** Every folder's file system still believes it can grow to its full apparent size. When the space they share runs out, the next commit in every open folder fails the same way E1 does:

- **With a quota on `@homes`,** the write into the image fails with a quota error instead of ENOSPC. The loop device turns either into an I/O error (inferred from the loop device's handling, which E1 shows for ENOSPC).
- **With per-image caps,** the caps still add up to more than the partition, by design.

**An emergency brake is possible, but it is a gamble** (inferred, not tested). When free space drops below a threshold, the service would make every open folder read-only, so new writes fail honestly with EROFS. It would then release the reserve so that data already accepted can be committed. Three things make it unreliable:

- The reserve must be larger than everything already accepted but not yet written. That is bounded by the kernel's dirty-page limits, typically several GB on a desktop.
- It must also cover what arrives during one polling interval (a fast disk writes 2 GB/s).
- Turning a running session read-only breaks every application at once, with errors in places that do not expect them.

**Behaviour when the partition fills:** writes are accepted and then lost, as in E1. The user learns of it at sign-out (`closed_data_may_be_lost`) or not at all.

**Costs.**
- **Space:** the reserve (a few GiB).
- **Time:** nothing.
- **Complexity:** low for the reserve, high for the brake.

**Interactions.**
- **Snapshots inside the folder** make it worse: deleting files frees nothing while snapshots hold them, and the folder still believes it has room.
- **Updates** are protected by the reserve.
- **With several users,** one user's download can make the others lose work.

**Verdict:** necessary, since some reserve is part of every option, but not sufficient.

### Option 2: allocate when opened, trim when closed (homed's default)

**What homed does, verified from its documentation and source** (homectl(1), https://www.freedesktop.org/software/systemd/man/latest/homectl.html; `src/home/homework-luks.c` in systemd's repository):

- **The default and its reason.** `--luks-discard=` "mostly defaults to off, since this permits over-committing home directories which results in I/O errors if the underlying file system runs full while the upper file system wants to allocate a block. Such I/O errors are generally not handled well by file systems nor applications." This is our problem, named by homed's authors as the reason for their default. On a real block device, not a loop file, discard defaults to on.
- **`--luks-offline-discard=`** defaults to on, "to ensure disk space is minimized while a user is not logged in".
- **At activation,** `home_setup_luks()` calls `fallocate` on the whole image when discard is off. The source comment says "If discarding is off, let's allocate the whole image before mounting". If there is not enough room it logs "Not enough disk space to fully allocate home" and activation is refused with ENOSPC.
- **Resizing and sharing.** homed's default for LUKS with btrfs is `--auto-resize-mode=shrink-and-grow`: grow at sign-in, shrink at sign-out. With `--rebalance-weight=` (default 100) it periodically splits the free space among active homes by weight. The system counts with a weight of 20; the interval is 1 to 15 minutes, and it shrinks homes before growing others.
  - Verified from homectl(1) and `homed-manager.c`.
  - A single user therefore gets about 100/120 of the free space and two users about 100/220 each (inferred from those weights).

**What users report** (verified, https://bbs.archlinux.org/viewtopic.php?id=258382):

- Sign-in refused with "Not enough disk space for home" although the partition had over 170 GiB free, because the 403 GiB image had been trimmed offline and could no longer be set aside in full. The fix people used was to turn discard on, which brings back the overcommit.
- systemd issue #22255 (verified) shows a related refusal ("doesn't fit into backing storage") that was fixed by sizing to the available space.

**What it costs us, measured:**

- **The leak.** Spec 23 section 6.7 measured about 256 MiB lost per sign-in with homed on btrfs. E6 reproduces it without homed (`e6-whole.out`): ten cycles of one `fallocate` call, 8 MiB written, trimmed at sign-out, took the partition from 256 to 2,577 MiB used while the image held 285 MiB.
  - **The cause, inferred and consistent with the numbers:** btrfs frees an on-disk extent only when nothing references any part of it. One large `fallocate` makes extents of up to 128 MiB. A few written blocks keep a whole extent, and the trim's hole-punching cannot free it. The next sign-in sets aside a new extent for the same hole.
  - **The cure, verified (E6, `e6-steps.out`):** the same ten cycles, setting space aside in 1 MiB pieces, lost nothing (partition used 291 MiB for an image of 285 MiB).
  - **What exactly leaks, and the cheaper cure (E7, T188, `e7-piece-size.py`, `e7.out`; build machine, kernel 7.2).** btrfs frees a disk extent only when no part of it is referenced any more, and a punch (a trim's, or the service's punch of the image's tail at sign-out) that cuts through an extent drops the reference to one part only: the whole extent stays on the partition, and the next sign-in allocates a new extent for the part punched. The space is "used" on the partition but counted in no file's allocation. With 1 MiB pieces no punch at a 1 MiB boundary cuts an extent, which is why E6's second run lost nothing. Without the trim (spec 26 section 10, rule 1), only the tail punch is left, and it cuts at most one extent per sign-out. Thirty cycles on a 64 GiB partition, the image grown to everything above a 4 GiB reserve, then punched beyond an end that moves by 8 MiB a cycle: punched at that exact end, the partition held 0 (1 MiB pieces), 8.0 (16 MiB), 29.6 (64 MiB), 60.4 (128 MiB), 131 (256 MiB) and 248 MiB (one call) more per cycle than the image; punched from the next multiple of the piece size, 0 for every size. The cost of that rounding is at most one piece less one MiB kept beyond a closed folder's file system.
- **Time at sign-in: negligible, verified (E5), but not in 1 MiB pieces on a large disk (E7).** On an empty 70 GiB btrfs, setting aside 1, 4, 16 and 64 GiB took 3 to 5 ms each. 16 GiB in 1 MiB pieces took 58 ms and 2.7 MB of the partition's metadata. Re-backing a 4 GiB folder at sign-in after a trim took 38 ms (E4).
  - These were measured in the build VM on the Mac's SSD, on a young file system.
  - **On a 1 TB partition (E7, a sparse file, so only metadata is written; 1017 GiB set aside):** 1 MiB pieces took 12.7 s (1,041,375 calls), 157 MiB of the partition's metadata, and the commit after punching it all back 5.8 s; 16 MiB pieces 0.83 s; 64 MiB 0.22 s, 2 MiB of metadata, a commit of 0.08 s; 128 MiB 0.19 s; 256 MiB 0.065 s; one call 0.04 s. The lab machine (1 TB NVMe, 944 GiB) measured 11.3 s for 1 MiB pieces in the service and 0.15 s for one `fallocate` of 900 GiB, so the build machine's numbers carry over.
- **Our default size (the whole partition) makes this option impossible as such.** A folder sized to the partition cannot be fully backed while anything else is on it, and two such folders can never be open together. homed avoids this with resizing (above), which is why option 4 below is option 2 plus resizing.
- **Snapshots inside the folder** use the folder's own space, so the folder sees them honestly. Space freed while open (a deleted file, a deleted snapshot) goes back to the partition only at sign-out.
- **NOCOW is required, and so is never snapshotting the images' subvolume.** Verified (E2, SNAP=1): after a read-only snapshot of `@homes`, a fully allocated image on a full partition failed at its first commit, as badly as a sparse one: I/O errors, read-only, last write lost. A snapshot shares the image's blocks, so every first write must be copied (copy-on-write) and needs new space. A reflink or dedupe of an image would do the same (inferred).
- **Discard must be off inside the folder while it is open.** Verified (E2, discard): with `discard=async` inside, the folder punched holes in its own allocation (2,048 to 1,932 MiB), and on a full partition the loop device logged 60 errors and `syncfs` failed with ENOSPC.
  - Also found: `mkfs.btrfs` trims the whole device by default, which threw away the allocation of a freshly allocated image (2,048 to 50 MiB). Folder creation must use `mkfs.btrfs -K`.
- **Behaviour when the partition fills:** nothing happens to open folders. A sign-in that cannot be backed is refused, cleanly.

### Option 3: fixed-size, fully allocated images

**What it is.** This is the homed wrapper's former layout (spec 23 section 6.7).

**Behaviour when full.** It behaves as option 2 when the partition fills, and an open folder can never be hurt. Sign-in needs no free space at all.

**Costs.** Every folder holds its whole size forever, so free space is not shared. That is against D101. A user who needs more space needs an explicit resize. This option is the simplest to build, and is the fallback if option 4 is judged too much.

### Option 4: the folder's file system sees the truth

Three ways were considered.

**(a) Bound the file system to what is allocated, and resize it online. Recommended.** The image's apparent size stays large: the whole partition, as today. The loop device and dm-crypt mapping cover all of it, and only the inner btrfs's own size is limited. Growing then needs no key and no change to the mapping, only `btrfs filesystem resize`.

Verified in E3 (`e3-backed-growing.sh`, `e3.out`), with a 300 GiB apparent image on a 6 GiB partition, 1 GiB allocated and the inner btrfs made 1 GiB (`mkfs.btrfs -b 1G -K`), mounted `nodiscard`, and the partition filled (data and metadata):

- **Writing into the full folder:** `dd` got ENOSPC from `write()` after 804 MiB, `syncfs` returned 0, and the kernel logged 0 loop or btrfs errors.
- **Growing:** after 640 MiB was freed elsewhere, setting aside the next 512 MiB and growing the file system online took 8 ms. 512 MiB more could then be written, again with no error.
- **Shrinking:** shrinking online from 1.5 GiB to 768 MiB took 0.04 s. Punching the image's tail then returned exactly 768 MiB to the partition, because whole pieces are freed.
- **Afterwards:** a write after the shrink was kept, the files were intact at the next mount, and scrub was clean.
- **The partition's third superblock copy (at 256 GiB)** was never written while the file system was smaller. Otherwise the full partition would have produced an error there (verified indirectly: 0 errors).
- **On a completely full partition, punching a hole itself failed** with ENOSPC (btrfs needs metadata space to free space). It succeeded once some metadata room was freed. So giving space back needs the reserve too.

E4 (`e4.out`) measured a sign-out on an 8 GiB folder holding 6 GiB, with every other file deleted:

| Step | Time | Result |
| --- | --- | --- |
| Shrink online to 4 GiB | 10.0 s | relocated about 2 GiB; tail punched |
| Trim | 0.02 s | returned 615 MiB more |
| Re-back the 4 GiB at the next sign-in | 0.04 s | |

All 30 files were intact. Shrinking costs the time to move what lies above the new end, at disk speed, so it needs a time limit. A shrink that is killed while it moves data leaves the size unchanged and the files intact (T617: 20 of 20). In a later series, on folders that were being written, one kill made btrfs force the folder read-only, 33 others did nothing, and 37 cancels (`btrfs filesystem resize cancel`) did nothing.

**(b) dm-thin with its low-water event.** Not recommended.

- A thin pool needs its own data and metadata devices. On our single btrfs partition those would be files on loop devices again, so it is another overcommitted layer, not an end to overcommit (inferred).
- Its useful feature is that it can queue I/O for up to `no_space_timeout` (60 s by default) instead of failing at once, and raise an event at `low_water_mark` (verified, kernel docs `device-mapper/thin-provisioning.rst`). After the timeout the I/O fails all the same.
- ChromeOS uses dm-crypt over LVM thin volumes per user on newer devices (recalled). It pairs that with aggressive cleanup (section 3).

**(c) Limits inside the folder (btrfs quota groups), set by the service from the partition's free space.** Not recommended.

- They give EDQUOT at `write()` (recalled).
- They do not bound the folder's own metadata or block-group allocation.
- Quota groups slow snapshots badly (spec 09, section 1.3), which matters with a snapshot every 15 minutes.

**Behaviour of (a) when the partition fills.** The service can no longer grow any folder. Each open folder runs until its own free space is used, and then applications get ENOSPC from `write()`, as on any full computer. Nothing is lost, and the warnings (section 3) have come first.

**Costs of (a).**

- **Space.** Each open folder holds its current size: what it uses, plus its share of the free space, plus anything freed since sign-in. A closed folder holds its file system up to the end of its last allocated block, and what it uses plus 128 MiB at least. Where another account exists or an update waits for room, that end is brought down first (section 5b; there is no trim since review 5, the cost is in spec 26 section 10).
- **Time.** At sign-in, about 0.2 s per TB set aside in 64 MiB pieces (E7; 1 MiB pieces took 11 to 13 s per TB, which is why they were replaced); milliseconds at each growth step. At sign-out, a shrink limited by a time budget (no trim since the fifth review).
- **Complexity.** A growth loop in the service (watch each open folder's free space every second or two; set aside a step; grow). A weighted share between open folders and the reserve, as homed does. A shrink at sign-out. Checks that each image stays NOCOW and unshared.

**Interactions of (a).**

- **Snapshots inside the folder** count against the folder's own size, so their cost is seen honestly. Deleting old snapshots when space runs low (spec 09's "history gives way") frees space inside the folder at once. The partition gets it back by a shrink while the person is signed in, or at sign-out if someone else can use it (section 5b).
- **Updates** draw on the reserve, which folders never receive. If more is needed, the service can shrink open folders.
- **Several users** share the free space by weight. A sign-in needs room only for its own share, and a small one at minimum.

### Snapshots inside the image, NOCOW and the outer partition: rules for every option that sets space aside

- **Images are NOCOW** (already so), are never snapshotted, reflinked or deduplicated, and `@homes` is excluded from any OS-level snapshot. The service checks each image at open: the NOCOW attribute, and no shared extents (FIEMAP's `SHARED` flag; inferred to be cheap enough, not measured). If an image fails the check, the service opens it only after re-allocating it, or says why it refuses.
- **Inside the folder:** `nodiscard` while open; `mkfs.btrfs -K` at creation; no trim (the design study trimmed at sign-out; removed after the fifth review).
- **How much confidence E2 gives.** It shows that writing into set-aside space with the partition's metadata full did not fail across five rounds, but the mechanism was not established. A metadata reservation that btrfs makes for these writes may come from its global reserve (inferred). A long run of the same test is on the build list.

## 3. Warnings: what tells the user, and when

**Where the signal comes from.** With option 4(a), one number is true for each user: **space you can still use = free space inside your folder + what the service can still grow it by** (the folder's share of the partition's free space above the reserve). The service computes it and polls the partition and each open folder every few seconds; btrfs has no low-space event (recalled). A second signal is the partition's free space above the reserve, for the system and the administrator.

**Proposed thresholds**, to be tuned with real use:

| Space you can still use | What happens |
| --- | --- |
| below min(10 %, 10 GiB) | a quiet notice, and snapshot thinning begins (oldest first, as spec 09 already says history gives way) |
| below min(5 %, 2 GiB) | a warning that stays until dismissed, naming what is using the space |
| below 512 MiB | an urgent warning |
| 0 | `write()` fails with ENOSPC inside the folder; a notification says the folder is full |

The reserve for the system is sized from what an update needs: one OS version, plus temporary files, plus room for btrfs metadata. It is to be measured; a few GiB is assumed.

**No separate "refuse new writes while there is still room to commit" threshold is needed under option 4(a).** The folder's size is that line, and nothing it accepts is lost. Under option 1 such a threshold would be the emergency brake described there, with its race.

**What others do.**

- **macOS, APFS.** Volumes share one container's free space, with an optional reserve and quota per volume (verified, Apple Disk Utility guide, https://support.apple.com/guide/disk-utility/dskua9e6a110). A notification comes at about 1 GB free, and a daemon purges purgeable files toward a free-space goal (about 15 GB in one test) in passes of rising urgency (verified, https://eclecticlight.co/2026/09/07/what-happens-when-a-macs-boot-volumes-run-out-of-space/). APFS volumes are one file system, not a file system on a file, so `write()` is honest (recalled).
- **Android.** Low storage is min(5 % of the total, 500 MiB); full is 1 MiB (verified, `StorageManager.java`: `DEFAULT_STORAGE_THRESHOLD_PERCENT_LOW = 5`, `DEFAULT_THRESHOLD_MAX_BYTES = 500 MiB`, `DEFAULT_FULL_THRESHOLD_BYTES = 1 MiB`). Apps can reserve space with `allocateBytes`, which "guarantees that bytes have been allocated" and deletes caches as needed (verified, developer reference). The system keeps reserved blocks that apps cannot use (recalled).
- **ChromeOS.** Per-user encrypted homes with cleanup in three stages: normal at 1 GiB free (caches), aggressive at 768 MiB (Android caches, then whole least-recently-used profiles), critical at 512 MiB, toward a 2 GiB target. It also frees space at sign-in when below critical. Verified, `disk_cleanup.h` and `disk_cleanup.cc` in ChromeOS platform2.
- **Windows.** Explorer warns at 200, 80, 50 and 1 MB free (verified, The Old New Thing, 2010). Since Windows 10 1903, about 7 GB of "reserved storage" is kept so updates and critical functions always have room (verified, Microsoft Tech Community, "Windows 10 and reserved storage").

**The lesson:** every one of them keeps a system reserve and cleans up in stages before the user is stuck. The ones that are honest at `write()` are honest because they do not stack one file system on a file in another. btrfs with per-file encryption would remove our stacking (spec 26 section 10), but no kernel we can ship has it.

## 4. Comparison

| | Open folder when the partition fills | Free space shared | Sign-in | Sign-out | Build cost |
| --- | --- | --- | --- | --- | --- |
| 1. Sparse + reserve | writes accepted then lost (E1), rarer | fully | instant | trim | low (brake: high, still a race) |
| 2. Allocate when opened, fixed folder size | safe (E2) | only while closed | ms (E5); refused if no room for the whole size | trim | low, but our default size makes it impossible |
| 3. Fixed size, always allocated | safe | no (against D101) | instant | nothing | lowest |
| **4a. Backed and resized (recommended)** | **safe; ENOSPC at `write()` (E3)** | **yes, by weighted share** | **ms; needs room only for a small minimum** | **trim + bounded shrink (E4)** | **medium** |

**Common to every option:** a system reserve, the warnings, and keeping `closed_data_may_be_lost` as a backstop for real I/O errors.

## 5. Recommendation and what to build and test, in order

**Recommendation: option 4(a).** It ends the silent loss by construction rather than making it rarer. It keeps D101's shared free space, and it is the design homed's authors settled on, minus the large-piece allocation that leaked.

**If the owner prefers the simplest safe thing now:** option 3 with a modest default size and a resize request. It is safe, but it gives up sharing until 4(a) is built.

**What to build, in order:**

1. **Stop the overcommit (the minimum that removes the loss).** At creation: `mkfs.btrfs -K -b <initial size>`, and the image set aside up to that size in 1 MiB pieces. Mount `nodiscard`. At sign-in: re-back the file system's size, in 1 MiB pieces, before mounting; refuse cleanly if there is no room. Keep the trim at sign-out. The folder does not grow yet: its size is a fixed default (say 32 GiB, or less on small disks).
2. **The system reserve.** A fixed amount kept free on the partition, never given to folders, sized from a measured update.
3. **Growth while open.** The service watches each open folder. When its free space falls below a step, it sets aside the next step and grows the file system, within the folder's share. Shares are weighted as in homed, applied at sign-in and every few minutes.
4. **Shrink at sign-out**, to what the folder uses plus a margin, within a time budget (for example 30 s). (Changed by T617: section 5b.) Commit the resize, then punch the tail, never the other way round.
5. **Image checks at open:** NOCOW set and no shared extents. `@homes` is excluded from any OS-level snapshot.
6. **Warnings and the snapshot thinning** of section 3, and the sign-in screen showing them and `data_may_be_lost`.

**What to test:**

- **A new Part C.** With the partition full while a folder is open, a large write gets ENOSPC at `write()`. `syncfs` and the sign-out succeed, nothing is lost, the next sign-in shows everything, and the kernel log has no loop or btrfs errors. Run it with two users open and with snapshots inside the folders.
- **The same with the partition's metadata full,** over many rounds rather than five (E2's open point), on x86_64 and aarch64 and on the shipped kernel 7.3.
- **Space over many cycles:** a few hundred sign-in/sign-out cycles with small writes, partition used tracked against images allocated (E6's check at scale). The F-style take-back cycles too (spec 23 section 6.13 lost space there).
- **Crash during each new step:** a power cut during growth (space set aside but the file system not grown: harmless, inferred), during a shrink (btrfs resize is transactional, inferred), and between the shrink's commit and the punch.
- **Timing on the lab machine** for sign-in re-backing and sign-out shrink at realistic sizes (100 GiB to 1 TB, an aged partition), within the lab's few-minute limit.
- **A race test:** a writer as fast as the disk allows against the growth loop, measuring how often it sees ENOSPC with room still on the partition, to set the step size and polling interval.

**What was built (on `main` since 2026-12-18, task T050, stage 1; the design as built is spec 26 section 10).** Items 1 to 5 of the list above, in a first form: the creation and sign-in of item 1, but the folder is grown at sign-in to its share of all the free space above the reserve rather than to a fixed default (D155, the owner's chosen behaviour), and rebalanced every 5 s and at every sign-in, sign-out and account creation (item 3, equal shares; not yet the stepwise growth, see below); the reserve of item 2 (4 GiB, at most an eighth of the partition, chosen from O25's measurement of the image on disk); the shrink of item 4 (10 s budget, taken out of the flush's ceiling of spec 26 section 6.6); the checks of item 5 (refused, not repaired; nothing in the image snapshots `@homes`: the guard is the check of every image's extents at every sign-in and once a minute for open folders). Not yet: item 6 (the service reports the levels of section 3; nothing shows them), the race test, the interruption tests for growth and shrink, the lab timings.

**After the second review** (independent, of the branch at a867dc5): a sign-out no longer waits for the space lock, and its shrink and trim, the wait for a resize of the same folder included, are bounded and come out of the flush's ceiling; resizes of one folder are strictly one at a time under a lock of the folder's own; a sign-out that fails after its folder stopped being watched, and a sign-in that finds its folder open and unwatched, allocate the folder's holes again and watch it, or refuse. Spec 26 section 10 has the detail. **After the third review** (of 0b8bf16): the sign-out's shrink and trim no longer run in a thread of their own; they run after the close's flush, only if it completed, and the service keeps no descriptor, thread or program on the folder's mount when it unmounts, so a folder nobody else holds ends with the plain last unmount as before D155; a folder whose shrink was skipped keeps its allocation until its next sign-in. **After the fourth review** (of b41e34b): the rule is written down, with a table of everything the service opens on a folder's mount (spec 26 section 10, "The locks"): the service unmounts a folder only when nothing of its own is there. A close sets the folder's leaving mark, which makes a step of the space manager on it return within one sub-step; the sign-out's wait for that step, and its flush, are given up only on a stall or, at the ceiling, when someone else holds the folder; the shrink's commit is a transaction commit, not a data sync (a completed shrink is committed by btrfs itself, read in the kernel's source); image-only work holds only the image; a close that fails after the trim allocates the folder's holes again before it returns. **After the fifth review** (of 6ba5a8a; the coordinator's decisions C1 to C4): machinery removed first. No trim of a folder anything can still write to (space goes back only by a shrink and the punch of the image's tail, so an open folder never has holes; measured cost about 840 MiB in a write-4-delete-3 GiB session, held until the next sign-in); no guess that storage has stopped (a close that cannot have its folder free of the service's own steps by the 120 s ceiling fails and leaves it open); a punch only after a shrink of the same call that succeeded, with no exclusive operation under way on the file system (read from sysfs, which holds across a restart of the service; also checked before every resize and by `adopt`); one close protocol for every caller. Spec 26 section 10, "The cut". **After the sixth review** (of ddf9c742): the mapping passes no discards, so no trim by anyone can punch an open folder; a flush thread of the service is tracked per folder, no mount is taken away under it, and on the held path the key leaves by retiring the mapping first; what the guarantee assumes is written down (spec 26 section 10, "What is assumed").

**Measured so far** (base runs 49935414680 and 49951895643, x86_64 VM, kernel as built; and root-only unit tests on the build machine, kernel 7.2, aarch64): with the partition filled (data and metadata) while a folder is open, a large write gets ENOSPC at `write()`, `fsync` and `syncfs` succeed, the sign-out says `closed`, every byte accepted is there at the next sign-in, and the kernel logs no loop or btrfs error; the same with a read-only snapshot inside the folder; three rounds with the partition's metadata full (short mode), no failed round. 30 sign-in/sign-out cycles with 8 MiB writes on the build machine: partition use 652 to 655 MiB throughout, the image 119 MiB after every sign-out (no leak). An old sparse image (file system 6 GiB, partition 6 GiB with 3 GiB taken): opened, shrunk to the 988 MiB that could be set aside, its data intact, in 0.27 s. Two folders: shared equally (within the band); what one gives back at sign-out goes to the other. **On 1 TB (T188, 2026-12-18):** the lab machine's sign-in took 12.7 s, 11.3 s of it setting space aside in 1 MiB pieces; in the test VM on a 1.1 TB partition, 24 to 27 s. With 64 MiB pieces punched only from their boundaries (E7), the VM's sign-in takes 1.5 s (0.39 s for the space step), its sign-out 0.2 to 0.45 s, and nothing leaks (spec 26 section 10, "Pieces"; test O29). **Found while building** (each handled in spec 26 section 10): btrfs's free-space figure does not count space punched or allocated since its last commit, so the partition's transaction is committed before every plan; an allocation can still meet ENOSPC slightly before the figure says, so allocation stops at the last piece it got; a shrink can be refused well above what is used (chunk packing), so it falls back to larger targets.

**An update asks for its room (on `main` since 2026-12-21, task T262).** The reserve alone is not what an update lives in. The updater (bootc) refuses to start unless the whole compressed image fits in the partition's free space (2.1 GB on 2026-12-21, however little it fetches), and with someone signed in the free space is the reserve, which is fixed. On a 16 GiB disk the update was refused in 1.3 s (2.0 GB available, 2.1 GB required), and on any disk it would be refused once the image outgrew the reserve. So the system has one update command, `rouge-update`, used by people, by Settings and by the automatic updates, and nobody is asked to type the updater's own commands:

- It reads what the target image needs (the sum of its layers, exactly what the updater checks, plus 256 MiB) and stops before asking anything when the machine already runs or holds that version.
- It asks the account service for that room (the `room` request). The service takes the space back from the folders of the people signed in, by shrinking them under their own locks while they are in use. No folder is left with less than its headroom (256 MiB, or a quarter of the folder when that is less), a folder that is busy is left out and never waited for, and a shrink that finds the person writing gives back at most what it took.
- The request aims at 8/3 of the layers' sum: the image unpacked over its zstd layers (3,564 MB over 1,343 MB on x86_64, T322), since an update that changes most of the image writes it unpacked. A gzip image is asked more than it writes. It was 9/4 while the layers were gzip (T1571). What the updater checks is still the need: an aim that cannot be met refuses nothing.
- The room is held for as long as the command's connection lasts (four hours at most), so that folders do not grow back into it while the update is written. When the command ends, the folders grow again at the next rebalance.
- Answers: staged, or nothing new (exit 0); the files of the people signed in leave too little, said plainly, with nothing staged and nothing held (exit 3); a folder was busy or the 25 s budget ran out, and the command tries again for 30 s before saying so (exit 1).
- The updater never outlives the command: it is ended at 3 h 30 min, or when the command is stopped.

Proved in VMs (updates tests R1 to R4, on the 16 GiB disk where the reserve is smaller than the need): the update is staged with `dev` signed in and runs after a restart; a folder too full to give is refused with the plain message; the power cut during a folder's resize leaves its data identical and the file system clean; a second person signs in while the room is held. Three outside reviews; their findings and the rulings are in T262's log. Not yet measured on real updates: how much an update writes against what the check asks (T265). The automatic updates' timer is in the image and not enabled: the update policy is not decided.

## 5a. Could we patch btrfs to encrypt each file, and drop the image? (checked 2026-12-16)

The owner asked whether we could carry the out-of-tree btrfs per-file encryption (fscrypt) patches in our own kernel, which is technically possible because the kernel is our own build element. A research agent checked the state of that work on 2026-12-16. **Short answer: not for users' data now.** Marks as elsewhere in this file: verified, recalled, inferred.

**Where the work stands.**

- **Not merged and not queued (verified).** Mainline at 7.4-rc7 has no `fs/btrfs/fscrypt.c` and no per-extent support in `fs/crypto`. The btrfs maintainer's queues (`for-next` of 2026-12-08 and `misc-7.5`) have no commit about encryption. Six small preparation patches were merged in 6.19; they encrypt nothing.
- **Latest posting: v7,** 43 patches, 2026-05-13, based on 7.1-rc3. An unposted work-in-progress v8 branch on 7.4-rc3, dated 2026-12-01, is in its author's public tree (verified).
- **The design is still disputed (from a mirror of the list; the list archive itself refused automated reading).** The btrfs maintainer aimed for 7.3 after an ack from the fscrypt maintainer. The fscrypt maintainer answered that it needs more work and has no testing plan; another reviewer called the I/O path design broken. The last message seen in the thread is from 2026-09-22.

**The on-disk format is not final (verified from the series' cover letters and code).**

- It changed in early 2026, and in August 2026 the author agreed to drop two fields; the v8 branch still has the old layout, so at least one more change is likely.
- The series sets an incompatible-feature bit that mainline kernels do not know, and that the series itself accepts only in btrfs's experimental build mode. A mainline kernel refuses to mount a file system with an unknown bit of that kind. The bit covers the whole partition.
- **Consequence:** a disk written with a version we carry could not be mounted by any standard kernel, and if the merged format differs nothing converts it. Every user's data would have to be copied off and back.

**Taking the key away at sign-out would be weaker than today (verified from fscrypt's documentation and the v8 code).** Files still open keep working after the key is removed. In the series, the user's whole master key stays in kernel memory until the last open file is closed. With one shared file system we could no longer shut down one user's file system to cut off a process that holds it, which is what section 6.6 of [26](26-account-service.md) does (inferred). So this design conflicts with the rule in Q155.

**Other findings.**

- **Size (verified):** 43 commits, 55 files, about 2,600 lines added. It changes the fscrypt core and the block layer's encryption code, which ext4 and f2fs share. It exists for 7.1-rc3 and 7.4-rc3; on our 7.3 it would be a backport nobody else runs.
- **Supported:** snapshots and reflinks (the reason for per-extent keys), compression with encryption, file-name encryption.
- **Disabled or refused:** send and receive, RAID5/6, fs-verity, automatic defragmentation, small files stored inside the metadata.
- **Visible without the key (fscrypt documentation):** file sizes, timestamps, permissions, extended attributes and the shape of the folder tree. Today all of that is hidden inside the image.
- **On a full disk** a write would fail at once, which is the gain this file is about (inferred; nothing in the series suggests a new trap).
- **Not verified:** that no v8 was posted between September and December 2026; scrub, balance, resize and quotas with encrypted files; the speed of its software path; whether any distribution ships it (none found).

**The options.**

| Option | Risk for "user data is never lost" |
| --- | --- |
| Carry it now for users | High: experimental code, a format likely to change with no conversion, a disk no standard kernel can mount |
| Carry it in a test kernel only, and run our account tests against it | Low. It would answer our real questions: key removal with files held open, snapshots every 15 minutes, a full disk, speed |
| Wait for the merge | None. The agent's own estimate is 7.6 or later, plus a stable release |
| Help upstream by testing | Low, and it gives a say before the format is frozen. Posting anything is the owner's decision; nothing was posted |

**What would change this:** a posted v8 acked by the fscrypt maintainer; the series entering the btrfs queue or linux-next; the flag leaving experimental mode; a statement that the format is final; a distribution shipping it.

**What it means for this proposal (the orchestrator's reading):** per-file encryption on btrfs is not close, and when it comes it will not give us today's sign-out guarantee without more work. So option 4(a) is worth building in full, not as a stopgap.

## 5b. What resizing costs on a used folder, and a limit by quota in its place (T452, measured 2026-12-22)

The owner asked what the resizing of D155 costs, why files have to be moved at all, and whether the size could simply be set and "virtualized". Three experiments answer with numbers. They ran on the build machine (kernel 7.2, a virtual disk) and the decisive ones again on the lab PC (the product's kernel 7.4, NVMe). Where the two differ, the lab PC's numbers are given.

**E9: the design as built, on a folder that has been used.** A folder is "aged" by sessions of writing files of mixed sizes, deleting at random, rewriting inside large files and signing out with the service's own shrink, until its data chunks are part full (5 to 11 of them under 75 % used).

| Folder (lab PC) | Sign-out shrinks that shrank | Seconds | Written during the shrink | Ends above its target by |
| --- | --- | --- | --- | --- |
| 10 GiB, new, half full | 10 of 10 | 0.02 to 2.6 | up to 1.6 GiB | 0 to 1 GiB |
| 10 GiB, aged, half full | 7 of 10 | 0.5 to 3.0 | up to 3.7 GiB | 2 to 4 GiB |
| 10 GiB, aged, 80 % full | 2 of 10 | 0.4 to 1.8 | up to 1.8 GiB | all of it, most times |
| 100 GiB, aged, half full | 4 of 6 | 4.3 to 10.1 | 3.2 to 12 GiB | 7 to 40 GiB |

- The cost grows with the folder. At 100 GiB two of six sign-outs ran into the 10 s limit and gave nothing back, after writing gigabytes.
- Most of what is written is written by tries that btrfs then refuses: a refused shrink has already moved data. The service tries its target, then steps up; each step moves more.
- An aged folder cannot reach used + 128 MiB. btrfs refuses below about one data chunk above what is used, and a balance first does not change that (measured on the build machine: 5 s and 1.4 GiB moved, still refused).
- A program writing 50 MB/s in the folder during a shrink saw no error; its slowest fsync was 0.16 s on the lab PC (2.8 s once on the build machine).

**E10: a limit by quota in place of a limit by size.** The folder's file system is as large as the image, the image is sparse, and a simple quota on the person's subvolume is the limit. Changing a limit then moves nothing.

- **The refusal is clean.** Buffered writes, writes with fsync and direct writes are refused at the write; a memory map gets SIGBUS. Nothing was accepted and refused later.
- **With the folder's options as built (discard in the background, metadata kept twice) it does not hold.** The partition was filled so that only the folder's remaining allowance plus a margin was free. The folder went read-only at every margin up to half its limit on the build machine (5 of 5 runs at 1 GiB), and in 2 of 3 runs on the lab PC. On the build machine a 64 MiB write that `write()` had accepted was gone after a remount, twice: E1's loss.
- **With discard at every commit and single metadata it held in every run:** 6 on the build machine, and 6 on the lab PC with files of mixed sizes at the limit, each with a margin of 256 MiB or 1 GiB. With no margin it went read-only.
- **Freed space does not all come back.** Over 30 rounds of writing and deleting, the partition kept 2 to 2.5 GiB more than the image held, still growing (0.1 GiB with the image's loop in direct I/O). The quota would let the folder write that space again. So something still has to watch the partition's real free space and lower limits: the 5-second loop does not go away.
- The quota counts metadata once where it is stored twice, and counts compressed sizes: tiny files with large attributes took 2.2 times the limit on the partition.
- It needs the mapping to pass discards, which reverses A2 of the account service's spec (what a reader of the disk learns about free blocks).

Twelve clean runs are not a proof, and what fails when the margin is wrong is the failure this whole design exists to prevent: a folder that goes read-only and an accepted write that is lost. The built design's failure is milder: it keeps more space than it needs and writes too much at sign-out.

**E11: the 5-second pass.** One pass with nothing to do is about 21 system calls and under a millisecond. But it asks the partition for a commit twice, so while anything writes on the machine the whole partition commits up to every 5 s where btrfs alone would every 30 s. Read in the source and confirmed by tracing a copy; how many more commits that makes in practice was not measured cleanly.

**What follows (the orchestrator's reading).**

- D155 stays until the owner decides otherwise: nothing here loses data. The quota design is not ready to replace it.
- **Decided on 2026-12-23 ([D404](../decisions/D404-a-folders-shrink-is-made-cheap-and-leaves-the-sign-out.md)):** the owner kept D155 with the three changes below, asked that giving space back run in the background and no longer delay the sign-out, and asked that the quota design keep being tested in the background. The changes are task T617, the tests T618.
- **Measured on 2026-12-23 (T617).** On used folders the full shrink gives almost nothing beyond cutting the empty end: nothing on ten of 10 GiB; 0.1 and 1.3 GiB on two of 100 GiB on the lab PC, after 21 GB written and 17 to 19 s each. The cut takes about 0.03 s, writes under 1 MB and was never refused (41 of 41). A folder that was full and then mostly emptied is another matter: 2.3 GiB of files left, 20.6 GiB still held after the cut, 3.5 GiB after a full shrink (7 s, 3.2 GiB written).
- **What is built (T617).** Spec 26 section 10 has the detail.
  - **The sign-out always cuts the empty end:** one resize to the end of the folder's last allocated block. It moves nothing. No other size is tried.
  - **Then, only where the room goes to someone, the shrink:** another account has a folder on the machine, or an update was refused for room. The new end is where the last block begins, then again, so each resize moves one block. A block of data gives back its length for what it holds; one of metadata is written twice; one under 64 MiB may give back nothing. Each block's space is returned before the next one starts, so the 10 s limit, a refusal or a power cut takes nothing from those before.
  - **It is not begun where btrfs would refuse.** The new end must be at least 1.75 times what the folder uses. In 54 recorded tries on worn folders and 10 on emptied ones, btrfs refused every size up to 1.62 times the use but for 4, after writing up to twice what the block held; from 1.93 times on it accepted every one. Nor is it begun for less than 1 GiB in all.
  - **The 5-second pass commits the partition only after the service's own resizes,** and before it makes one. A pass with nothing to do asks for no commit (before: one each pass).
- **Accepted: on a machine with one account, a folder that was filled and then emptied holds its space after the sign-out.** It is that person's own space. An update's room request takes it back while they are signed in, and one that was refused makes the next sign-out give it back.
- **Not built: giving back in the background while the person is signed in.** It was written and measured, then dropped. While btrfs shrinks a file system, that file system really is smaller, so a person copying at that moment can be told that the disk is full with gigabytes free. Stopping the shrink takes time: 1.4 to 1.6 s on a disk of 200 MB/s, in which the folder accepted 592 to 1,000 MiB more, and 7.25 s once on a CI machine, where a copy was refused. No fixed amount of room is safe on a slow enough disk. Moving the blocks with the file system's balance command leaves the size alone and is to be tried as a task of its own.
- Not measured: a folder of several hundred GiB, a year of real use where this was 4 sessions, power cut during a quota run, and the quota design on a partition that other things fill.

## 6. Not verified

- **Whether btrfs guarantees** that writing into set-aside NOCOW space never needs new metadata space. E2 found no failure in five rounds with metadata full; a mailing-list thread titled "fallocate does not prevent ENOSPC on write" exists, but its content could not be read (the page refused the fetch).
- **Timings on real hardware,** on an aged partition, and at sizes above 64 GiB. All numbers here come from a VM on an SSD with young file systems, except the lab machine's sign-in on 1 TB (T188) and E7 on a 1 TB sparse partition.
- **The cost of the FIEMAP shared-extent check** on a large image.
- **Option 1's emergency brake,** and a quota on `@homes` producing the same loss as ENOSPC (inferred from the loop device's error path, which E1 shows for ENOSPC).
- **homed's own behaviour on our kernel** was not run; its behaviour here is from its documentation and source.
- **Pages that refused automated reading,** so their claims rest on search snippets only: the systemd-devel threads about "No space left on device" at homed login, and lore.kernel.org.

## The experiments' files

In [experiments/31-disk-full](experiments/31-disk-full/), with the scratch path changed from the one used.

| Experiment | Script | Output |
| --- | --- | --- |
| Shared helpers (outer partition on a sparse file, image, dm-crypt with a random key, inner btrfs, filling data and metadata) | `lib.sh`, `fillmeta.py` | |
| E1: silent loss with a sparse image | `e1-sparse-loss.sh` | `e1.out` |
| E2: allocated image on a full partition | `e2-allocated-full.sh` | `e2-nodiscard.out`, `e2-discard.out`, `e2-outer-snapshot.out` |
| E3: bounded file system, grow and shrink | `e3-backed-growing.sh` | `e3.out` |
| E4: sign-out shrink and trim, sign-in re-backing | `e4-shrink-time.sh` | `e4.out` |
| E5: `fallocate` and punch timing, 1 to 64 GiB | `e5-fallocate-time.sh` | `e5.out` |
| E6: allocate at sign-in and trim at sign-out, one piece against 1 MiB pieces | `e6-allocate-at-signin-leak.sh` | `e6-whole.out`, `e6-steps.out` |
| E7 (T188): piece size against time and metadata on 1 TB, against the leak over 30 cycles (punch at the exact end, or from the next multiple of the piece), and the partition's metadata nearly full | `e7-piece-size.py` | `e7.out` |
| E8 (T188, round two): why a folder grown to 1 TB refuses a shrink to its target (a 1 GiB data chunk made while it was large, which btrfs does not move to a size that cannot hold it whole), and what a refused try costs | `e8-shrink-floor.sh` | `e8.out` |
| Shared helpers for E9 to E11, in Python (the same rig; the image, its mapping, the service's shrink ladder and its budget) | `lib.py` | |
| E9 (T452): the built design's shrink on an aged folder against a new one, at 20, 50 and 80 % use; variants (the smallest size btrfs takes, a balance first, 256 MiB chunks, a partition of another size) | `e9-aged-shrink.py` | `e9-young.out`, `e9-aged.out`, `e9-variants.out`; lab PC: `e9-lab-aged-50.out`, `e9-lab-aged-80.out`, `e9-lab-young-50.out`, `e9-lab-aged-50-100g.out` |
| E10 (T452): a limit by simple quota: the refusal (a), the image against the limit (b), the promise with the partition filled (c), freed space coming back (d), the cost with snapshots (e) | `e10-quota.py` | `e10a.out` to `e10e.out`; lab PC, part c with mixed sizes: `e10c-lab-*.out` |
| E11 (T452): what one pass of the 5-second loop does | `e11-loop-cost.py` | `e11.out` (spoilt by other runs on the machine, as it says) |

The environment: a Linux build machine (an OrbStack machine on a Mac), kernel 7.2.12, as root, with loop-mounted scratch file systems of 4 to 70 GiB (sparse; E7: 64 GiB and 1 TB; E8: 1 TB) under a scratch folder in the machine's home. That folder was deleted afterwards, with no loop device, mapping or mount left.

E9 and E10's part c were also run on the lab PC (x86_64, kernel 7.4.0, NVMe), as root, with nobody signed in, in a scratch folder on the machine's own subvolume, removed afterwards.

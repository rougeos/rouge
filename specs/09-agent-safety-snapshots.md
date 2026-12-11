# 09. Agent safety: continuous snapshots, seeing and undoing changes

Status: **Partly decided.** Since this was written the owner decided: agents work on live files with snapshots and undo (D38); history covers `user`, `apps` and `config`, with folders an agent cannot reach snapshotted less often (D39); off-machine backup built on snapshots is a launch feature (D100). Where the text below still presents these as questions, the decisions win. The remaining defaults are Q100. Decided: btrfs inside each user's encrypted folder, for copy-on-write and snapshots (D36); the OS must make agent work safe, with continuous snapshotting of the user's files as one means (D37). This spec also relies on D23 (agents reach `user/` read-write by default), D25 (each user's folder holds exactly `apps/`, `config/` and `user/`), D26 (apps reach `user/` read-write), D28 (per-user encryption, unlocked at sign-in) and D34 (each user's apps and images live in their own folder). See [open-questions.md](open-questions.md). [05-agent-runtime.md](05-agent-runtime.md) describes the agent containers and the other safeguards; [04-state-model.md](04-state-model.md) describes the folder layout. Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

## Summary

**The promise.** Whatever an agent or an app does to your files, you can see what changed and undo it, without losing your own work done in the meantime.

**The recommended design, in plain words.**

1. **Agents work on your real files**, as they do today. Nothing changes for the agent or for the apps you use alongside it.
2. **The system takes snapshots of your files** (a snapshot is a frozen, read-only copy of a folder that costs almost nothing to make, because it shares all its data with the live folder until something changes). It takes one when an agent task starts and ends, every minute while an agent is writing, and every 15 minutes while anything else is writing. Nothing is taken while nothing changes.
3. **The system writes down who changed which file**: which agent task, which app, or you. It learns this from the kernel, which reports every file change together with the process that made it, and every agent and app runs in its own process group.
4. **"Undo this task"** puts back only the files that task changed, from the snapshot taken when it started. If you changed one of those files after the agent did, your version is kept and the agent's "before" version is offered beside it. Nothing else in your folder moves.
5. **Old snapshots are thinned** (all from the last hour, one per hour for a day, one per day for two weeks) and history gives way to your files when space runs low: it never stops you from saving. The figures in items 2 and 5 are proposals (Q100).
6. **For work you want to approve first**, an agent task can instead run on its own private copy of your folder (a writable snapshot), and you accept its changes, whole or file by file. This is a proposed option per project, not the default; live files are the default (D38), and the related overlay idea is deferred (Q103).

**Why this and not more.** One mechanism, snapshots plus a record of who wrote what, covers agents and apps alike (D26), costs nothing visible while you work, and does not change how agents or apps behave. Section 3 shows what breaks without each of the pieces kept here, and section 2 why the private copy is an option rather than the default.

**What snapshots cannot do.** They cannot undo anything that leaves the machine: a sent email, a pushed commit, a deleted cloud resource, money spent. They cannot unread a file an agent sent out. They do not protect against a stolen credential. Those are handled by the other layers in [05](05-agent-runtime.md): no access to settings or app data by default, network allowlists, credentials held by the agent manager, approvals, and an audit log (section 8).

## Terms used

- **Subvolume:** a btrfs folder that can be snapshotted on its own. `apps`, `config` and `user` are each a subvolume ([04](04-state-model.md) section 1.1).
- **Snapshot:** a copy of a subvolume made by sharing its data, not copying it. Read-only snapshots are the history. A **writable snapshot** is a private branch that can be changed independently.
- **Copy-on-write (COW):** btrfs never overwrites data in place; a change is written elsewhere, so the old version stays available to any snapshot that still refers to it.
- **Reflink:** a copy of a file that shares the original's data, made in an instant regardless of size. Restoring a file from a snapshot is a reflink, not a byte copy.
- **Transaction commit:** the moment btrfs makes a batch of changes durable on disk. Creating a snapshot waits for one.
- **Quota groups (qgroups):** btrfs's accounting of how much space each subvolume and snapshot uses. Known to slow snapshots badly (section 1.3). **Simple quotas (squotas)** are a cheaper variant since Linux 6.7.
- **fanotify:** a kernel interface that reports file changes on a whole filesystem, with the process that made each change.
- **cgroup:** the kernel's process group. Each agent environment and each Flatpak app runs in its own ([05](05-agent-runtime.md) section 2, [03](03-app-model.md) section 5), so a process's cgroup names the agent or app it belongs to.
- **Writer:** whatever changed a file: an agent task, an app, or "you" (our own desktop programs, such as the file manager, acting on the user's request).
- **Task:** one request to an agent, from the prompt to the agent's answer ([05](05-agent-runtime.md) section 2, "Session"). The unit the user undoes.
- **envd:** the root system service that runs agent environments and creates snapshots ([05](05-agent-runtime.md) section 2). In this design it also keeps the change record. The name may change; the role is what matters.
- **History area:** the place in the user's encrypted filesystem, beside the three folders and not visible inside them, where snapshots and the change record live.

## 1. What "continuous" means on btrfs

### 1.1 What a btrfs snapshot costs

- **Time.** A snapshot copies one tree root in the metadata, so it is "instantaneous", but creation "needs to flush dirty data that belong to the subvolume and this step may take some time" ([btrfs docs: subvolumes](https://btrfs.readthedocs.io/en/latest/Subvolumes.html)). In practice a snapshot waits for a transaction commit, so its cost is whatever is waiting to be written. A btrfs developer put it as "most of the performance penalty should come from the metadata writeback, not the snapshot creation itself" ([linux-btrfs, January 2021](https://www.mail-archive.com/linux-btrfs@vger.kernel.org/msg93409.html)).
- **Current numbers.** On kernel 7.3.1 in November 2026, an Incus user measured snapshot-based copies at 86 ms on a quiet pool, 123 ms with 23 instances running, and 0.11 to 0.14 s with quotas off or simple quotas, but 4.5 to 6.4 s with full quota groups after deletions, for minutes ([incus-spawn issue 2061](https://github.com/Sanne/incus-spawn/issues/2061)). Tens to low hundreds of milliseconds is the expectation for our case **(to measure, section 11)**.
- **Space.** Zero at creation. Afterwards, a snapshot holds every block that has since been changed or deleted in the live folder. Its cost is the churn since it was taken, not the folder's size. Deleting a file does not free its space while a snapshot still holds it ([openSUSE snapper docs](https://doc.opensuse.org/documentation/leap/reference/html/book-reference/cha-snapper.html)).
- **Not a hidden I/O cost while idle.** Snapshots that nothing writes to cost nothing. The cost appears in writes (each first change to a shared block is a fresh allocation and more metadata) and in deletions (below).

### 1.2 How many snapshots a filesystem tolerates

There is no documented limit: "There are no restrictions for subvolume creation" ([btrfs docs](https://btrfs.readthedocs.io/en/latest/Subvolumes.html)). The guidance is community experience, and it varies:

- Community advice on the btrfs list: keep under about 300 per subvolume, under 100 if the schedule allows; others report 2,000 to 10,000 usable "in most cases", with quotas making it much worse ([linux-btrfs thread "limits on number of snapshots"](https://lore.kernel.org/linux-btrfs/970dff73-3501-327e-3c19-a0fe529889f5@knorrie.org/T/), summarized from search results; the page refused direct fetch, **unverified** in detail).
- **A stress test with numbers.** Dave Chinner overwrote 10,000 random 4 KB blocks of a 4 GB file between snapshots, 1,000 times. Snapshot creation went from a few milliseconds at first to 1.5 s at 50 snapshots, 7.5 s at 200, 15 s at 500, levelling at about 30 s; write throughput fell to about half by 10 snapshots and about 15% of baseline later. The btrfs developers' answer: a near-worst-case workload for btrfs (small random direct writes explode metadata), and the time goes to metadata writeback, not the snapshot itself ([linux-btrfs, January 2021](https://www.mail-archive.com/linux-btrfs@vger.kernel.org/msg93409.html)). A user's documents folder is nothing like this; a VM image or a busy database inside it is (section 1.4).
- **Our target:** at most about 200 snapshots of `user/` in heavy use, typically far fewer, and a proof that 500 is still acceptable (section 11, step 2).

### 1.3 Known pitfalls

| Pitfall | What happens | What we do |
| --- | --- | --- |
| **Quota groups** | Accounting "can slow down transaction commits and lead to unacceptable latencies, especially in cases where snapshots scale up" ([btrfs docs: qgroups](https://btrfs.readthedocs.io/en/latest/Qgroups.html)). Benchmark: with 100 files and 10,000 snapshots, 717 s without quotas versus 14,171 s with qgroups ([simple-quotas cover letter, LWN, May 2023](https://lwn.net/Articles/930797)). Users report snapshot creation and deletion taking minutes with qgroups on. | **No qgroups.** Space is managed from free space, not per-snapshot accounting (section 5). Simple quotas (Linux 6.7, [btrfs pull for 6.7](https://lkml.iu.edu/2310.3/07216.html)) are cheap but "always report exclusive == shared", so they cannot say what deleting a snapshot would free ([LWN](https://lwn.net/Articles/930797)). This also changes [05](05-agent-runtime.md)'s idea of a per-environment btrfs quota group. |
| **Snapshot deletion cost** | Deletion is instant for the directory; the space is freed later by a background cleaner whose work depends "on the amount of shared blocks" and "the number of currently queued deleted subvolumes" ([btrfs docs](https://btrfs.readthedocs.io/en/latest/Subvolumes.html)). The next snapshot's commit can wait behind it ([incus-spawn issue 2061](https://github.com/Sanne/incus-spawn/issues/2061)). | Delete a few at a time, during idle moments, not in bursts. Never delete right before a task-start snapshot. Measure (section 11, step 3). |
| **Fragmentation** | Every snapshot turns the next overwrite of a shared block into a fresh allocation elsewhere. Files rewritten in place (databases, VM images, torrents) fragment. | Put such files in a folder without history (section 5.4). |
| **Files marked no-COW** (`chattr +C`, used for VM images and some databases) | A snapshot forces copy-on-write once per block anyway, so frequent snapshots undo the benefit and fragment the file ([Fedora users list](https://lists.fedoraproject.org/archives/list/users@lists.fedoraproject.org/thread/6JDNY6TKASMAMPS3JDL4KKRGM4L6JWGK/)). No-COW files also have no checksums or compression. | Same: folder without history. |
| **Defragmentation** | `btrfs filesystem defragment` "will break up the reflinks of COW data (for example files copied with cp --reflink, snapshots or de-duplicated data)", which "may cause considerable increase of space usage" ([btrfs docs](https://btrfs.readthedocs.io/en/latest/btrfs-filesystem.html)). | Never defragment the user's filesystem automatically. No `autodefrag` mount option. |
| **Databases and open files** | A snapshot is a point-in-time copy of the whole subvolume, equivalent to a sudden power cut for every file in it. SQLite and most databases are designed to recover from that, but only if the database file and its companions (`-wal`, `-shm`, `-journal`) are taken from the same snapshot. | Restore companions together (section 4.4). Test SQLite under constant writes (section 11, step 8). |
| **Nested subvolumes** | Snapshots are not recursive: a subvolume inside `user/` shows up as an empty directory in a snapshot of `user/`. | This is how exclusions work (section 5.4). |
| **Space not coming back** | Deleting files does not free space while history holds them; freed space after snapshot deletion appears with a delay ([snapper docs](https://doc.opensuse.org/documentation/leap/reference/html/book-reference/cha-snapper.html)). | The space policy acts on free space early and waits for the cleaner (section 5.2). |

### 1.4 Timer, events, activity, or a mix

| Trigger | What it buys | Cost | Recommendation |
| --- | --- | --- | --- |
| **Timer only** (hourly, like Time Machine) | Simple | A file you create at 10:05 and an agent deletes at 10:40 is in no snapshot: lost | Not enough alone |
| **Task start and end** | Exact "before" state for every task; the unit the user undoes | One commit per task boundary | **Yes** |
| **Every agent step** (before each tool call, through harness hooks) | Undo per step | A commit every few seconds per agent; hooks differ by harness **(unverified for Codex and Antigravity)** | **No** by default. The harnesses' own checkpoints already give per-step undo inside a session (section 9). Revisit if the proof shows snapshots are cheap enough |
| **On write activity** (a short timer that runs only when the subvolume changed) | Bounds how much work can fall between two snapshots; nothing taken while idle | A cheap check: a subvolume's generation number advances with every transaction, so "unchanged since the last snapshot" costs one lookup ([btrfs-subvolume](https://btrfs.readthedocs.io/en/latest/btrfs-subvolume.html)) | **Yes** |
| **Before a destructive or bulk operation** | Protects the files about to go | We do not know an operation is bulk until it has started | **Yes, as soon as it is noticed:** a burst of deletions or rewrites by one writer triggers a snapshot at once (section 5.3) |

**Recommended schedule for `user/`:**

- At the start and the end of every agent task. If nothing changed since the last snapshot, the last one is reused.
- Every **1 minute** while an agent task is running and `user/` has changed, every **15 minutes** while only apps or the user are writing. Nothing while nothing changes.
- At once when a burst is detected (section 5.3), before app installs and updates ([03](03-app-model.md) section 5), and before any restore (so every undo can itself be undone).

The 1-minute figure bounds the window in which something created and destroyed is lost. The whole schedule is a proposal (Q100), to confirm with the measurements in section 11.

## 2. Two models, and the pick

### 2.1 Model A: agents write to the live folder; snapshots plus a change record give undo

**What the user experiences.** Agents behave as they do on any machine: files change as the agent works, the user's editor and apps see the changes at once, a preview server serves the new code. Afterwards the agent manager shows "changed 14 files, created 3, deleted 2" with a diff, and an "Undo this task" button. The file manager shows earlier versions of any file.

**Protects against:** accidental destruction (the most common failure, [05](05-agent-runtime.md) section 3), botched refactors, mass deletion, an app or agent encrypting or corrupting files, a bad app update corrupting its data (if `apps/` is covered, section 6).

**Does not protect against:** the user seeing half-finished work while the agent is still running; two agents editing the same project at the same time and stepping on each other; anything outside the filesystem (section 8). Undo after the fact also relies on the user noticing.

**What must be built:** scheduled snapshots and thinning in envd; the change record (fanotify, section 3); undo with conflict detection (section 4); the space policy (section 5); the views in the agent manager and the file manager (section 9).

### 2.2 Model B: each task works on its own writable snapshot; the user accepts the result

**Mechanism.** At task start envd takes a read-only snapshot of `user/` (the *base*) and a writable snapshot of it (the *branch*), and mounts the branch into the agent's container at the same path as `user/`. The branch costs nothing until the agent changes files. At the end, envd lists what the branch changed against the base (section 3.2) and the user accepts all, some, or none. Accepting a file reflinks it into the live folder and renames it into place, which is instant and atomic for each file. Afterwards both snapshots are deleted. This replaces the overlayfs "review mode" in [05](05-agent-runtime.md) section 3: no copy-up of large files, and nothing overlay-specific for git or databases to trip over.

**What the user experiences.** The agent's work is invisible until accepted. The user's apps, editor and preview servers do not see it. An agent's own apps, running inside its container, do. At the end, a review screen: every change, accept or reject.

**Conflicts.** For each path the branch changed, envd compares the live file with the base:

- Live unchanged since the base: the agent's version is applied.
- Live changed too (by the user, an app, or a task accepted earlier): a conflict. For text, a three-way merge is offered (base, live, agent), the same as `git merge-file`; for anything else, the user picks one or keeps both ("report.docx" and "report (agent).docx").
- Two agents in review mode on the same files: whichever is accepted first applies cleanly; the second sees ordinary conflicts.
- **Git repositories are a special case.** Merging a repository's `.git` folder file by file would corrupt it when both sides committed. Within a git working tree, the right merge is git's own: offer the agent's work as a branch fetched from the agent's copy, which is what parallel-agent tools do today ([container-use](https://container-use.com/introduction)). This is extra work and is the main cost of model B.

**Protects against:** everything model A does, before the fact rather than after; agents interfering with each other or with the user's ongoing work; half-finished states.

**Does not protect against:** the same outside-the-filesystem actions as A. Also: the agent works on a copy frozen at task start, so it cannot see the user's later edits, and long tasks drift. Excluded folders (section 5.4) are empty in the branch, because snapshots are not recursive.

**What must be built:** everything in A except that attribution is free (the branch holds only that task's writes), plus branch mounting, the review screen, three-way merge, and git-aware acceptance.

### 2.3 Comparison and the pick

| | A: live plus undo | B: branch plus accept |
| --- | --- | --- |
| Agent and user see each other's work | Yes, immediately | No, until accepted |
| Works for apps (D26) | Yes | No: an app cannot be given a branch per session in any reasonable way |
| Knows who changed what | Needs the change record (section 3) | Free |
| User's work during the task | Kept; conflicts only on files both touched | Kept; conflicts only on files both touched |
| Effort for the user | None unless something went wrong | A review after every task |
| Partial acceptance | Undo per file | Accept per file |
| Hard parts | Attribution; interleaved writes to the same file | Merge, git repositories, drift on long tasks |
| How agents work today | Same as on any machine | Like a cloud agent opening a pull request |

**Pick: A by default, B as a per-project "review first" option.** The deciding argument is D26: apps write to `user/` live, so model A's machinery is needed whatever agents do. Building B as the default would add a second mechanism, and a review step after every task, while A must exist anyway. B's strengths (no interference, approval before the fact) matter for some projects, so it stays available per project or per task, built on the same snapshots.

**Decided since (D38):** agents work on the user's live files with continuous snapshots and undo, which is model A. Model B as a per-project option remains a proposal; the overlay variant of it is deferred until agent work starts (Q103).

### 2.4 Other models considered

- **Per-file "before" copies taken at first write.** The kernel could pause an agent's first write to each file while envd saves a reflink of the original ([fanotify pre-content events](https://lwn.net/Articles/1015987), Linux 6.14 and later; whether a pre-modify event landed in mainline is **unverified**). That would make undo exact without depending on snapshot timing. It does not cover deletions or renames, it adds a synchronous step to every first write, and it duplicates what snapshots already give. Kept as a refinement if the proof shows real losses inside the 1-minute window.
- **Shadow git repository per folder** (Gemini CLI, Cline, Docker's agent; section 10). Needs a git repository or a project root, skips large files, copies data into git objects. Snapshots do the same job for the whole folder at lower cost.
- **Read-only `user/` with a writable project folder** ([05](05-agent-runtime.md) section 3, a tightening option). Still useful for untrusted repositories; not a replacement for undo.

## 3. Knowing who changed what

### 3.1 Why it is needed

Without attribution, "undo this task" can only mean "restore every file that changed between the task's start and end". During a ten-minute task, the user may have saved a document, an app may have written downloads, another agent may have worked. Restoring everything that changed would throw their work away, which breaks the promise. With attribution, undo touches only the task's own files.

### 3.2 What changed: comparing snapshots

Two read-only snapshots can be compared with `btrfs send --no-data -p OLD NEW`, which produces a stream of metadata-only instructions ("faster and useful to show the differences in metadata", [btrfs-send](https://btrfs.readthedocs.io/en/latest/btrfs-send.html)), including create, rename, unlink and rmdir operations ([send stream format](https://btrfs.readthedocs.io/en/latest/dev/dev-send-stream.html)). This is the ground truth for "what is different between these two moments". `btrfs subvolume find-new` is cheaper but misses deletions and empty files ([linux-btrfs, 2021](https://lore.kernel.org/all/CAN4oSBe4UR1BA_QpPoAWor0p7ijBNAZqWEgSy13oaRKc-t5MPg@mail.gmail.com/)), so it is not enough. Snapshot comparison does not say who made a change.

### 3.3 Who changed it: the options

| Option | How | Reliability | Cost | Verdict |
| --- | --- | --- | --- | --- |
| **fanotify on the whole filesystem** | envd (root) places one filesystem mark on the user's filesystem for close-after-write, create, delete and rename events. Each event carries the writer's process ID; its cgroup names the agent environment or app, or "you" for our own desktop programs ([fanotify(7)](https://man7.org/linux/man-pages/man7/fanotify.7.html), [fanotify_mark(2)](https://man7.org/linux/man-pages/man2/fanotify_mark.2.html)) | Good. Gaps: writes through memory-mapped files raise no modify event (the close-after-write event still names the file); a process that exits before envd reads the event cannot be looked up (envd asks for a process handle with the event, `FAN_REPORT_PIDFD`; a cgroup-ID record would be better and does not exist **(unverified)**); the queue can overflow, which is reported, not silent. Filesystem marks on a btrfs subvolume were long refused and gained support in late 2023 ([patch series](https://lore.kernel.org/linux-btrfs/CAOQ4uxhX8pKJTk7LetsR=jdpe8hDAM-qLR+FtQ_DgDjayuJW6A@mail.gmail.com/T/)); whether a filesystem-wide mark set through a subvolume works on our kernel is **unverified** (section 11, step 5) | Kernel work per event; one user-space daemon. To measure | **Recommended** |
| Mount marks per agent | Each agent container gets its own mount of `user/`; a mark on that mount sees only that agent's writes, with no process lookup | Create, delete and rename events are refused on mount marks ([fanotify_mark(2)](https://man7.org/linux/man-pages/man2/fanotify_mark.2.html)), so deletions are invisible | Low | Fallback if the filesystem mark is refused |
| eBPF security hooks (BPF LSM) on open-for-write, unlink and rename, keyed by cgroup ID | Exact, synchronous, no race with exiting processes | Strong | Needs BPF LSM enabled in our kernel (we build it, D18) and more code we own | Kept in reserve if fanotify's process lookup proves lossy |
| Snapshot comparison per writer | Give every writer its own branch (model B) | Exact | Only possible for agents in review mode | Used in model B |
| Overlay per agent | Agent's writes go to an upper layer | Exact | Copy-up of large files, overlay quirks; [05](05-agent-runtime.md) already lists them | Replaced by model B's writable snapshot |

### 3.4 The change record

- envd keeps, per user, an append-only record in the history area: for each interval between two snapshots, each path changed, the kind of change (created, modified, deleted, renamed from or to), the writer (task ID, app ID, or "you") and a fingerprint of the file as the writer left it (inode number, size and change time; enough to notice a later change on a local filesystem).
- Events are merged in memory: a file written 10,000 times in a minute is one entry per writer per interval.
- At each snapshot, envd checks the record against the snapshot comparison. Paths the comparison shows but no event explained are recorded as "changed by an unknown writer"; the user sees them as such. Attribution never silently guesses.
- The record is also the file-change part of the agent audit log ([05](05-agent-runtime.md) section 3) and of the per-app write record ([03](03-app-model.md) section 5).
- Limitation: an app acts for the user, so "changes by app X" includes what the user typed into app X. Undoing an app's changes is for when the app misbehaved, and the review screen says so.

## 4. Undo that keeps the user's own work

### 4.1 Undo one task (the main action)

For task T, with its start snapshot S and its entries in the change record:

1. Take a snapshot first, so the undo itself can be undone.
2. For each path T changed:
   - **No one touched it after T** (the current fingerprint matches T's last one): put back the version from S. If the file did not exist in S, move it to the undo bin rather than deleting it (section 4.3).
   - **Someone changed it after T** (the user, an app, another task): a conflict. The current file stays. The user sees both and chooses: keep current, take the version from before T, or keep both.
   - **Someone else wrote it during T, interleaved with T:** also a conflict; the record cannot separate their changes inside one file.
3. **Later tasks that built on T.** If a later task changed files T created or changed, the manager says so and offers to undo both, or to skip those files.
4. Report what was restored, what was skipped and why.

Restoring is a reflink from the snapshot, renamed into place: instant, whatever the size of the file **(reflink from a read-only snapshot into the live subvolume, through the bind mounts in use, to verify, section 11, step 6)**.

### 4.2 Restore one file or folder

From the file manager or the manager: pick a version from the list of snapshots in which the file differs, then "restore" (replace, after a snapshot) or "restore as a copy". Restoring a folder applies the same rule to each file in it.

### 4.3 Deleted and renamed files

- **Deleted by the task:** restored from S to the same path. If that path is now taken by something else, the restored file gets a " (restored)" suffix.
- **Created by the task:** removed on undo by moving it to an undo bin in the history area, kept as long as the snapshot that follows; never deleted outright.
- **Renamed or moved by the task:** moved back if the target is unchanged since and the original path is free; otherwise treated as a conflict. A renamed folder is handled as one move, then its contents as above.
- **Files created and deleted within one snapshot interval:** not recoverable. That is what the 1-minute cadence during agent work bounds.

### 4.4 Groups of files that must move together

A database is several files: `x.db` with `x.db-wal`, `x.db-shm` or `x.db-journal`. Restoring one without the others can corrupt it. Undo and restore always move such groups together, from the same snapshot. The same applies inside a git repository: undoing a task that ran git commands restores the repository's tracked files and its `.git` folder as one unit, or flags the repository as a conflict when someone else also changed it.

### 4.5 Rolling back the whole folder

Available, as "restore everything in this folder to how it was at 10:00", and implemented the same way as a folder restore: per file, reflinks, a snapshot first. Swapping the whole subvolume would be faster but needs every app to let go of it, which means signing out; it is not offered. Whole-folder rollback is the blunt tool; the manager steers users to per-task undo, because rolling back loses everything done since, by anyone.

### 4.6 Large files

Restore is a reflink, so a 50 GB file restores in an instant **(to measure)**. Comparing large files is not: "show what changed" shows sizes and times for binary and large files, and a content diff only for text under a size limit.

## 5. Retention and space

### 5.1 Thinning

Kept, per subvolume:

- every snapshot from the last hour;
- one per hour for the last 24 hours;
- one per day for the last 14 days;
- each task's start and end snapshots for 48 hours, so recent tasks undo exactly. After that, undo of an older task uses the nearest older snapshot, and edits made between that snapshot and the task, which the change record knows about, are shown as conflicts instead of being lost.

Snapshots are only taken when something changed, so a quiet day costs one or two. A heavy agent day stays under about 200 (60 + 23 + 13 + task boundaries, many of which coincide with minute snapshots). Retention is a proposal for the owner (Q100).

### 5.2 A disk budget defined by free space

btrfs cannot cheaply say how much space each snapshot holds (section 1.3, quota groups). So the budget is defined by what is left, as Time Machine counts its local snapshots as available space and drops them "when space is needed" ([Apple](https://support.apple.com/102154)):

- History may use space as long as free space in the user's folder stays above a **floor** (proposed: 15% of the folder's size, at least 5 GB) and history stays under a **ceiling** (proposed: 30% of the folder's size, estimated in the background).
- Below the floor, envd deletes snapshots in thinning order, oldest first, a few at a time, and waits for the space to come back. It never deletes the most recent snapshot, the start snapshot of a running task, or anything less than an hour old, unless nothing else is left.
- **History gives way to the user's files.** The user must never fail to save because of history.

How the user's folder grows inside its encrypted image (homed resizes images) bears on what "free" means; to settle with the account-service proof ([04](04-state-model.md) section 14, Q52).

### 5.3 When space runs out, or a writer goes wild

- **Bursts.** If one writer deletes or rewrites many files in `user/` in a short time (proposed: 200 files or 2 GB within 60 seconds), envd takes a snapshot at once and tells the user which writer and how much. For an app, it also freezes the app's cgroup and asks "continue or stop". For an agent, the task is already undoable, so it notifies without freezing (an owner question, Q100).
- **Filling the disk to erase history.** A misbehaving or malicious writer could write junk until history is deleted, then destroy files with no way back. The floor policy therefore first looks at who is consuming space: if one writer accounts for most of the growth since the last snapshot, envd freezes it and asks before deleting history older than the burst. Windows shows the failure mode this avoids: shadow copies "deleted because shadow copy storage could not grow in time" ([Microsoft Q&A archive](https://learn.microsoft.com/en-us/archive/msdn-technet-forums/1886c270-fc4c-41b5-b25f-3a8d52a4a8a7)).
- **Truly out of space** (only the protected snapshots left): agents are paused, the user is told, and the storage panel opens.

### 5.4 Exclusions and churned large files

- **How exclusion works:** a folder with no history is its own subvolume inside `user/`. Snapshots of `user/` skip it (section 1.3). "Turn off history for this folder" converts it: create a subvolume, reflink-copy the contents in, swap the names. It needs nothing writing inside the folder at that moment.
- **Excluded by default:** nothing in `user/` the user created. Outside `user/`, everything re-downloadable: `config/cache/` (the user's Flatpak installation and caches, [04](04-state-model.md) section 9.3) and the agent manager's container image storage and nested container storage ([05](05-agent-runtime.md) section 2). These should be their own subvolumes from creation.
- **Suggested, not imposed:** VM images, large databases, datasets. When a large file is rewritten in place (detected from the change record), the file manager suggests turning off history for its folder.
- **Downloads and video.** A 4 GB download deleted the next day stays in history up to 14 days. The storage panel shows "deleted files still held by history" with a "free this space now" action, which deletes the snapshots that alone hold them.
- **Build outputs** (`target/`, `node_modules/`, `build/`) churn heavily inside projects. Snapshotting them is harmless while they are small; large ones are the main space risk for developers. Proposal: envd converts folders marked with a `CACHEDIR.TAG` file (a convention build tools such as Cargo use **(unverified which tools write it)**) into excluded subvolumes when they first appear. To decide after measuring real churn.
- **Removing a file from history after the fact** (making a snapshot briefly writable to delete one file) is possible in btrfs but turns history into something that is no longer a faithful record. Not proposed.

### 5.5 How the user sees and reclaims space

The storage panel shows: space used by files, by apps, by history, and "held only by history" for the largest deleted files; the oldest point that can be restored; and actions to free history older than a date, for one folder, or for one large file.

## 6. Scope

| Area | Covered? | Schedule | Undo granularity |
| --- | --- | --- | --- |
| `user/` | **Yes** | Section 1.4 | Per task, per file, per folder |
| `apps/<app>/` | **Yes (D39)** | Proposed: hourly when changed; before every install and update of that app; at the start of any agent task granted access to that app's folder (D23) | Whole app folder ("restore this app's data to yesterday"); its files are the app's internals, so per-file restore is not offered by default |
| `config/` (except `config/cache/`) | **Yes (D39)** | Proposed: hourly when changed; before OS updates; at the start of any agent task granted access to an area of it | Per area (`network`, `display`, `secrets`, …; [04](04-state-model.md) section 9.3) |
| `config/cache/`, container storage | No | Excluded (section 5.4) | Re-download |
| Agent environment homes (`apps/<agent-manager>/envs/<env>/home`) | Covered by the `apps/` schedule | | Per environment ("reset environment" already exists in [05](05-agent-runtime.md)) |

**Why cover `apps/` and `config/`:** agents can be granted access to both (D23); an app update can migrate its data badly; a settings change can lock the user out of a network. The cost is low: these change far less than `user/`. Restoring an app's data alongside the app's previous version (Flatpak keeps the previous commit) gives "roll back this app update" for free; this needs the store's cooperation ([03](03-app-model.md)).

**Boundaries.** Snapshots exist only while the user is signed in: they are taken by envd inside the user's mounted, encrypted filesystem, and they are kept there, encrypted with it (D28). Nothing runs for a user who is signed out, so nothing can change their files then. Snapshots are not visible inside the user's folder (D25): neither agents nor apps can read old versions or delete history. Removing a user removes their history with their folder. A user reset (empty `apps/` and `config/`) also removes their history for those two, after one confirmation.

## 7. Who can do what to history

- Only envd, running as root, creates, deletes and reads snapshots. The agent manager, the file manager and Settings ask envd; each request is authorized for the signed-in user through polkit ([05](05-agent-runtime.md) section 5).
- Agents cannot list, read, or delete history, and cannot ask for a restore. Whether an agent may read old versions to repair its own mistakes is an owner question (Q100): it would also let an agent read files the user deleted.
- A rootless container cannot delete subvolumes it cannot reach, and the history area is not mounted anywhere an agent or app runs. The `user_subvol_rm_allowed` mount option stays off ([btrfs mailing list](https://lore.kernel.org/linux-btrfs/CAJCQCtQZBdXcLdgF9yShz=7iT9E2krC=U8MrcPYkW7g=CeB2Hg@mail.gmail.com/T/)).

## 8. What snapshots cannot make safe

Stated plainly. Snapshots cover the files in the user's own folder, on this machine, for as long as history keeps them. They do nothing about:

| Not covered | Example | Where it is handled |
| --- | --- | --- |
| **Actions outside the filesystem** | Sending an email, posting a message, pushing or force-pushing code, deleting a cloud resource, cancelling a subscription, buying something | Network allowlist and per-domain prompts; approvals for consequential actions; audit log ([05](05-agent-runtime.md) section 3, safeguard table: network policy, approval flows, audit log). Undo cannot reach a remote system; only prevention can |
| **Reading and leaking files** | A prompt-injected agent sends tax documents to an attacker, or includes a `.env` file in a request to an allowed domain | Network allowlist; scoped mounts or read-only `user/` for sensitive folders; warnings on secrets found in mounted projects ([05](05-agent-runtime.md) section 3, "What the default does not stop") |
| **Credentials** | An agent uses or copies a token it was granted; a stolen token keeps working elsewhere | Credentials held by the manager, per-environment copies, proxy injection; `config/` and `apps/` not mounted (D23) ([05](05-agent-runtime.md) section 3, secret isolation) |
| **Spending** | Tokens, cloud bills | Budgets and quotas ([05](05-agent-runtime.md) section 2, resource limits) |
| **Damage nobody notices in time** | A subtle backdoor added to code, a wrong number in a spreadsheet, noticed after history expired | "Show what changed" after every task (section 9); review mode for sensitive projects; git |
| **The disk itself** | Disk failure, theft, loss | Snapshots are not a backup. Off-machine backup is a launch feature (D100); its design is proposed in [20](20-backup.md) (Q102) |
| **Changes in excluded folders** | A VM image, a folder the user turned history off for | The user's choice, shown in the folder's properties |
| **Writes inside one interval** | A file created and deleted within the same minute | The cadence bounds it (section 1.4) |
| **A kernel exploit** | Root on the host can delete history | Container hardening; Q20 |

**The layers, together:** (1) isolation: a container with `user/` only, no settings or app data (D23); (2) network policy with an allowlist; (3) credentials held outside the agent; (4) approvals for actions that leave the machine; (5) snapshots and undo for everything that stays on it; (6) an audit log of commands, file changes and network requests; (7) budgets. Snapshots are layer 5. They make the most common failure, accidental destruction, cheap to recover from, which is what lets the other layers stay permissive enough for agents to be useful.

## 9. How the user sees it

Behavior only; visual design belongs to the desktop spec.

- **Agent activity timeline** (agent manager): one entry per task, with its time, the agent, a one-line summary from the harness, and "changed N files, created N, deleted N". Entries for apps and unknown writers appear in a separate "file history" view in Settings, so the agent timeline stays readable.
- **Show what changed:** the list of files a task changed, each with a diff for text and before-and-after for images, and sizes for the rest. Available while the task is still running.
- **Undo this task:** section 4.1. Before acting, the manager shows what will be restored and every conflict. Afterwards, "Redo" is available (it is a restore from the snapshot taken before the undo).
- **Undo per file:** from the same list.
- **Versions in the file manager:** for any file or folder, the list of earlier versions with who changed it ("Claude Code, task 'fix tests'", "Photos", "you") and when; open, compare, restore, restore as a copy. For a folder: "show deleted files", restore them.
- **Notifications:** bursts (section 5.3), space pressure, and a reminder when history is about to expire for a task the user never reviewed (optional).
- **Review mode** (model B, per project): the review screen replaces "show what changed"; accept all, accept per file, discard, resolve conflicts.
- **Harness checkpoints stay.** Claude Code's `/rewind`, Gemini CLI's `/restore` and similar keep working inside a session; the OS undo is the layer below that also covers shell commands, subagents and other writers, which harness checkpoints do not (section 10).

## 10. Prior art

| System | What it does | Take | Avoid |
| --- | --- | --- | --- |
| **macOS Time Machine local snapshots (APFS)** | About one snapshot per hour, kept 24 hours; removed "when space is needed on the disk or when they are older than 24 hours"; counted as available space ([Apple](https://support.apple.com/102154), [Mac User Guide](https://support.apple.com/guide/mac-help/mh35933/mac)) | Space counted as free and yielded on demand; invisible until needed | Hourly is too coarse for agents; no notion of who changed what |
| **Windows Volume Shadow Copy and Previous Versions** | Block-level snapshots; at most 64 per volume in the documented versions; oldest deleted first when the storage limit is hit; a write burst can delete all of them ([Microsoft](https://learn.microsoft.com/en-us/troubleshoot/windows-server/backup-and-storage/shadow-copies-deleted-run-file-classification-infrastructure), [HPE guide](https://hpe.com/psnow/resources/ebooks/a00112781en_us_v8/GUID-A154D223-7A99-4F23-8F99-7A91B6539254.html)) | "Previous Versions" in the file manager is the right interaction | Silent loss of all history under pressure: our floor policy pauses the writer first (section 5.3) |
| **Windows File History** | Copies changed user files every hour by default, kept forever by default, or "until space is needed" ([Microsoft Learn](https://learn.microsoft.com/en-us/training/modules/employ-file-recovery-windows-client/3-explain-file-history)) | Per-file version browsing | Full copies to another disk: a backup, not cheap local history |
| **snapper (openSUSE)** | btrfs snapshots before and after package operations, a timeline, number and space limits; space limits rely on quota groups; `/home` not snapshotted by default; `undochange` reverts files between two snapshots, per file or all ([openSUSE docs](https://doc.opensuse.org/documentation/leap/reference/html/book-reference/cha-snapper.html)) | Pre and post snapshots around an operation (our task boundaries); per-file undo between two snapshots; thinning by age | Quota groups for space limits; no attribution, so undoing between two snapshots reverts everyone's changes in that window |
| **Timeshift** | System snapshots only; "users' home directories are excluded by default"; btrfs mode needs a fixed subvolume layout ([README](https://raw.githubusercontent.com/linuxmint/timeshift/master/README.md)) | Nothing for user files | A system-rollback tool; our OS image already rolls back through bootc |
| **ZFS automatic snapshots** | Common setups keep 4 at 15 minutes, 24 hourly, 31 daily, 8 weekly, 12 monthly; retention passed by the scheduler ([zfs-auto-snapshot](https://github.com/stuvusit/zfs-auto-snapshot)) | Thinning tiers | Hundreds of snapshots kept by default; on btrfs we aim lower |
| **ChromeOS** | Per-user encrypted home, cloud sync for files, no local file history; the Linux container has a manual backup and restore that replaces the whole container ([Google](https://support.google.com/chromebook/answer/9592813?hl=en)) | Per-user encryption, which we share (D28) | Whole-container restore as the only undo |
| **Claude Code checkpoints** | A checkpoint per prompt; tracks only its own file-editing tools; "A file that only Bash commands changed isn't tracked"; subagent edits usually not restored; restoring can discard changes made by others after the checkpoint ([docs](https://code.claude.com/docs/en/checkpointing)) | Undo tied to the user's prompt, which is our "task" | Tracking only one tool's writes; overwriting other writers' changes. The OS layer fixes both |
| **Gemini CLI, Cline, Roo Code, Docker's agent** | A shadow git repository beside the project, committed at each step or turn; Docker's needs a git repository and skips new files over 2 MiB ([Gemini CLI](https://geminicli.com/docs/cli/checkpointing/), [Cline](https://docs.cline.bot/core-workflows/checkpoints), [Docker](https://docs.docker.com/ai/docker-agent/features/snapshots/)) | Snapshot at turn boundaries only when files changed | Per-project, git-only, size limits |
| **container-use (Dagger)** | Each agent works in its own container on its own git branch; the user merges ([container-use](https://container-use.com/introduction)) | The model-B shape, and git-native acceptance for repositories | Git-only |
| **Fly.io Sprites** | Agent machines with whole-filesystem checkpoints "in about a second", restorable in place ([Fly.io](https://fly.io/sprites/checkpoint-restore.md)); a user forum reports checkpoint bugs ([forum](https://community.fly.io/t/sprites-become-unusable-when-agents-checkpoint/27678)) | Checkpoints as an agent-visible tool | Whole-machine rollback as the only undo: loses everyone else's work |
| **Olo Agent Armada** | No sandbox; History and Recorder to scrub back through agent actions ([Olo README](https://github.com/benmyles/olo)) | The timeline as the way into undo | No file undo at all |

The common gap: no system above attributes changes to writers and undoes one writer's changes while keeping everyone else's. Coding-agent checkpoints come closest but only see their own tool's writes.

## 11. Proof experiment

Another agent runs these. Environment: an aarch64 Linux VM (OrbStack is fine), a current kernel (record the version), btrfs inside a LUKS2 image file standing in for a user's folder, with `apps`, `config` and `user` subvolumes and a history area at the top level, as in [04](04-state-model.md) section 1. Quotas off unless a step says otherwise. Scratch files under the project's gitignored `build/`. Record every number in a table in the report.

1. **Snapshot latency.** Fill `user/` with 200,000 files, 20 GB, a mix of sizes (a source tree, photos, a 5 GB file). Take 100 snapshots idle, then 100 while `fio` does buffered random 4 KB writes in `user/`, then 100 during a large `git checkout` and a build. Record p50, p99 and max creation time, and `fio` write latency p99 in the second before and during each snapshot. **Pass:** p99 creation under 500 ms idle and under 2 s under load; no foreground write stalled over 500 ms.
2. **Snapshot count.** Repeat step 1's loaded case with 50, 200 and 500 existing snapshots, each separated by realistic churn (check out a different commit of a large repository, or rewrite 1% of the files). **Pass:** at 200, creation p99 under 1 s and `fio` throughput within 20% of zero snapshots; at 500, record the numbers.
3. **Deletion.** Delete the 50 oldest snapshots at once, then 50 one per 10 seconds; measure write latency and the next snapshot's creation time while the cleaner runs. Repeat with simple quotas on, and with full qgroups on, to confirm the pitfall. **Pass:** paced deletion causes no stall over 1 s; full qgroups confirmed worse.
4. **Comparing snapshots.** Between two snapshots, script 1,000 changes among the 200,000 files: modifications, creations, deletions, renames of files and of a folder, a file created and deleted in the interval. Run `btrfs send --no-data -p` and `btrfs receive --dump`. **Pass:** every surviving change reported exactly, including deletions and renames; under 2 s.
5. **Attribution.** envd stand-in as root with one fanotify filesystem mark (close-after-write, create, delete, moves, with names and process handles) on the user filesystem. Writers: two rootless Podman containers with `user/` bind-mounted (one with `--userns=auto` and an idmapped mount), a Flatpak-like process in its own cgroup scope, and a host process. Each runs 10,000 scripted operations including very short-lived processes (`sh -c 'echo x > f'`), `mmap` writes, renames and deletes. First record whether the filesystem mark is accepted on a btrfs subvolume on this kernel, and if not, test mount marks. **Pass:** at least 99.9% of operations attributed to the right writer, the rest reported as unknown (never misattributed); overflow events observed and handled when forced; envd's CPU under 3% of one core during `git clone` of a large repository and `npm install`.
6. **Undo.** Script a task: modify 50 files, delete 10, rename a folder, create 20, rewrite a SQLite database, run `git commit` in a repository. During the task, the "user" edits 3 of the same files and 5 unrelated ones, and a second "agent" edits 2 other files. Run undo for the first task. **Pass:** unrelated and second-agent edits byte-identical to before the undo; the 3 shared files reported as conflicts and untouched; everything else byte-identical to the start snapshot; the database opens and passes `PRAGMA integrity_check`; restoring a 5 GB file takes under 1 s (reflink across subvolumes, through the bind mount); redo restores the pre-undo state exactly.
7. **Space policy.** Set a floor; simulate a day of churn (20 GB downloaded and deleted, a build folder rebuilt 10 times); then a runaway writer filling the disk. **Pass:** the user's own writes never fail with "no space"; history is thinned in order; the runaway writer is frozen before any snapshot older than its burst is deleted; the background estimate of history size is within 10% of the truth and costs under a minute per run.
8. **Databases under snapshots.** A process commits SQLite transactions continuously in WAL mode while 100 snapshots are taken. **Pass:** the database copy in every snapshot opens and passes `PRAGMA integrity_check`.
9. **Review mode.** Writable snapshot branch mounted into a container at the same path as `user/`; the agent edits files while the user edits some of the same; accept per file with a three-way merge for text. **Pass:** non-conflicting changes applied atomically; conflicts reported; a git repository changed on both sides is handled as a branch, not merged file by file.
10. **Cadence check.** With 1-minute snapshots during a 2-hour scripted agent session plus thinning, count snapshots at the end and measure total history space. **Pass:** under 200 snapshots; numbers recorded for the owner.

## 12. Risks

| Risk | Mitigation |
| --- | --- |
| Snapshot creation stalls writes on a busy filesystem | Skip when unchanged; measure (steps 1 and 2); lengthen the cadence if needed; no qgroups |
| Snapshot deletion bursts stall the next snapshot | Paced deletion in idle moments (step 3) |
| fanotify cannot mark a btrfs subvolume, or loses writers that exit quickly | Mount marks plus snapshot comparison; BPF LSM hooks in reserve; "unknown writer" shown, never guessed |
| History fills the disk | Floor and ceiling on free space; history yields; storage panel |
| A writer fills the disk to erase history | Freeze the dominant writer before deleting older history (section 5.3) |
| Large churned build outputs and downloads | Exclusions, `CACHEDIR.TAG` proposal, "free this space now" |
| VM images and databases fragment | Folders without history, suggested automatically |
| Users trust undo as a backup | Say plainly in Settings that history is on the same disk; off-machine backup at launch (D100, [20](20-backup.md)) |
| Users never look at what changed | Task summaries in the timeline; reminders before history expires; review mode for sensitive projects |
| Undo of an app's changes also reverts the user's typing in that app | Stated in the undo screen; per-file choice |
| Model B's git handling is real work | Model B is an option, not the default; ship it after model A |

## 13. Edits other specs would need

**[05-agent-runtime.md](05-agent-runtime.md):**

- Summary item 2, second bullet, and section 3 "Snapshots": replace the schedule ("every 15 minutes while an agent is writing", "7 days") with a pointer to this spec's schedule and retention (sections 1.4 and 5.1).
- Safeguard table, first row: the change record is fanotify on the user's filesystem, checked against snapshot comparison (section 3 here); per-file and per-task undo with conflict reporting.
- Safeguard table, "Overlay view with reviewed merge-back", and "the user can tighten: review mode": replace overlayfs with a writable btrfs snapshot per task (model B, section 2.2 here); note git-aware acceptance.
- Section 2, "Resource limits", disk: drop "a per-environment btrfs quota group"; quota groups slow snapshots badly (section 1.3 here). Use periodic accounting with warnings, or simple quotas if measured acceptable.
- Section 2, "Mounts": in review mode the `user` mount is the task's branch, not the live subvolume.
- Section 2, "Where environments and images are stored": `containers/storage/` and each environment's `containers/` should be separate subvolumes, excluded from history.
- Section 5, "Snapshots and undo": add `UndoTask(task)` returning restored files and conflicts, `Versions(path)`, `RestoreAsCopy`, `SetHistory(path, on/off)`, `HistoryUsage()`, and `Accept(task, paths)` for review mode; task start and end must reach envd from the manager (it already drives the harness, so no harness hooks are required).
- Section 3 "What the default does not stop": point to section 8 here.
- Proof experiment step 6: move to this spec's section 11.
- Open questions: Q31's snapshot budget is now specified here as a floor and a ceiling to confirm (Q100).

**[03-app-model.md](03-app-model.md):**

- Section 5, "What D26 costs, and what limits the damage", items 1 to 3: point to this spec. The schedule for `user/` is this spec's, not "hourly"; the per-app write record is the same change record kept by envd (not by "the desktop"); burst detection, freezing the app's cgroup and the thresholds are in section 5.3 here.
- Add: `apps/<id>/` is snapshotted before each install and update of that app, so the store can offer "roll back this update" for the app's data together with Flatpak's previous commit (section 6 here).
- Section 4.1 or 6: `config/cache/flatpak/` should be its own subvolume, excluded from history.
- Section 9: removing an app leaves its folder in history until it expires; say whether removal also purges it (owner question below).

**[04-state-model.md](04-state-model.md)** (not asked, noted for completeness): section 1.1 should name the history area at the top level of the user's filesystem and the excluded subvolumes (`config/cache`, container storage); section 10 should say what reset and removal do to history.

## 14. What is unverified

- Snapshot creation and deletion times on our kernel and a desktop-like workload (section 11, steps 1 to 3). Current numbers come from one Incus report and an older stress test.
- Community limits on snapshot counts (the btrfs list thread could not be fetched directly).
- That a fanotify filesystem mark can be set on a btrfs subvolume on our kernel, and how often the writer's process is already gone when envd reads an event.
- Whether a fanotify pre-modify event is in mainline.
- Reflink from a read-only snapshot into the live subvolume through the bind and idmapped mounts used for containers.
- That `btrfs send --no-data` reports every deletion and rename as expected (documented commands exist; behavior to test).
- How homed's image resizing interacts with the free-space floor.
- Which build tools write `CACHEDIR.TAG`.
- Per-step harness hooks for Codex and Antigravity.
- The 64-shadow-copy limit applies to older Windows versions; current Windows limits were not checked.

## 15. Questions only the owner can answer

Questions 1, 3 and 8 are answered (D38, D39, D100) and kept for the record. The rest are Q100.

1. **Default model:** live with undo (recommended), or review-first for every agent task? Review-first is safer before the fact and costs a review after every task. **Decided: live with undo (D38).**
2. **Retention and budget (Q100):** 14 days of daily history, task undo exact for 48 hours, a floor of 15% free and a ceiling of 30% for history: acceptable, or different numbers?
3. **Scope:** cover `apps/` and `config/` as proposed, or `user/` only? **Decided: all three folders (D39).**
4. **Bursts:** freeze an app that deletes or rewrites many files and ask (recommended), and only notify for agents? Or freeze agents too?
5. **Exclusions:** should the OS automatically exclude build-output folders (`CACHEDIR.TAG`) and suggest excluding VM images, or leave every exclusion to the user?
6. **Agents and history:** may an agent read old versions of files (to repair its own mistakes)? It would also let it read files the user deleted.
7. **Removal:** when the user deletes a file or removes an app, should they be able to purge it from history at once ("delete for good"), for privacy?
8. **Backup:** is off-machine backup of `user/` in scope for v1, given that history is on the same disk? **Decided: yes, a launch feature (D100); design in [20](20-backup.md), Q102.**

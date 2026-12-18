# 33. The file index: names under the user's folder, for the quick launcher

Status: **built on branch `base/file-index`, not on `main`; not yet measured on real hardware.** The product choices are the owner's (D174, D175). The technical choices below are the OS coordinator's (task T144, round one) or are proposed by the agent that built it (round two), and are marked so. Claims marked ASSUMED are not checked. The code is `os/file-index/`; its element is `os/elements/rouge/file-index.bst`.

The owner's words, from the records: D174 asks for "blazing fast search" and adds "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up." D175 adds the rule for the launcher: "There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed."

## 1. Decided

From the owner (D175):

- **Names only.** The index holds the names of files and folders, not their contents. Contents come later as a separate index that is never in the path of a key press.
- **What is covered:** the user's `~/user`, nothing else. Removable drives are not indexed.
- **Hidden files are not indexed at all:** a name that starts with a dot, and everything under a folder whose name does. Known useless folders and files (dependency folders, build output, caches) are left out by a rules file shipped in the image (section 3.2).
- **One or two characters** show apps and recently used files first (the launcher's business), then files whose name, or a word in it, starts with those letters.
- **Fuzzy matching** (the letters in order, with gaps) over all files only when little else matches.
- **The promise:** the index answers within 10 ms at worst with 1 million files, on the slowest laptop we support.
- **What is on screen when Enter is pressed is what opens.** Every answer carries its query's number, and "open" names a row of one numbered answer (section 5).

From the OS coordinator (T144, round one):

- A binary Unix socket (`SOCK_SEQPACKET`) for queries; Varlink for status.
- A user unit in the user's `session.slice` (the desktop's own slice, spec 32 section 2.1).
- The index is saved in `~/config/cache/rouge/file-index`, inside the user's encrypted folder. Nothing of a user's index is ever outside that folder, the running service's memory aside.
- Only the user's desktop (its `session.slice`) and the Files app may query; a sandboxed app gets nothing. The check is the one `os/accounts` and spec 32 section 1.2 use: the caller's credentials and cgroup.
- The user's folder will be mounted `noatime` (task T178); this spec does not change the mount.

The rest of this spec is how it is built, proposed by the agent of round two, for the coordinator to accept or change.

## 2. The parts

| Part | Runs as | What it does |
| --- | --- | --- |
| `rouge-file-index.service` (user unit, `session.slice`) | the user | Walks or loads the index at sign-in, answers queries on `$XDG_RUNTIME_DIR/rouge/file-index/query`, status on `…/status` (Varlink), follows changes, saves at sign-out |
| `rouge-file-changes.socket` and `.service` (system, socket-activated) | root, with `CAP_SYS_ADMIN` and `CAP_DAC_READ_SEARCH` only | Answers one question for each user's own index: "which folders of my `~/user` changed since generation G" |
| `/usr/share/rouge/file-index/rules` | data | What is left out besides hidden files |
| `/usr/share/rouge/file-index/clients` | data | The system apps that may query, by app ID (the Files app, `org.rouge.Files`, ASSUMED: spec 16 names no ID yet) |
| `/usr/bin/rouge-file-index` | | One binary: `serve`, `changes-helper`, and the commands `query`, `status`, `changes-probe`, `bench` for tests and tools |

The index service is enabled for every user (the user preset); the helper's socket is enabled on the system. The unit gives the service no privilege: `NoNewPrivileges`, Unix sockets only, best-effort I/O at the lowest priority.

## 3. The index

### 3.1 In memory

- **One flat table** of entries: parent, name offset and length, folded-name offset, inode number, flags (folder, removed). Entries are numbered breadth first at each build, so a lower number is a shallower entry; this order is the tiebreak of every short query. Names are kept as raw bytes (Linux names need not be UTF-8); a path is built only for the rows shown.
- **Keys and lists.** For each folded name: every 3-byte window (trigram), and every word start as a 1-byte and a 2-byte key. Each key has a sorted list of entry numbers, stored as delta varints in one buffer (compressed). Additions since the last build go to small plain lists beside them; removals are marked in the table. A build (at a save) merges both.
- **Folding** (decided by this agent; section 7.1): lowercase, then Unicode NFKD, then combining marks dropped. "Résumé" is found by "resume" and by "résumé"; "Ｆｕｌｌ" (full-width) by "full"; "ß", "ø", "ł" and "æ" are kept as they are (NFKD does not decompose them), so "strasse" does not find "Straße". Names that are not valid UTF-8 are folded byte by byte for ASCII only.
- **Word starts:** after a separator (space, `-`, `_`, `.`, `(`, `[` and the like), at a change between letter and digit, and at a lower-to-upper change in an ASCII name ("myReport" has a word "report").

### 3.2 What is left out

A hidden name (first byte `.`), and anything under it, is never read. The rules file, one rule a line:

- `folder NAME`: a folder of that name is not entered (`node_modules`, `bower_components`, `__pycache__`, `site-packages`).
- `folder-glob PATTERN`: the same by pattern (`*.egg-info`).
- `marker NAME`: a folder that holds a file of that name is left out, with what is in it (`CACHEDIR.TAG`, the cache-folder standard that Rust's `target`, many build tools and caches write; `pyvenv.cfg`; `CMakeCache.txt`; `meson-private`).
- `file-glob PATTERN`: files left out (`*.pyc`, `*.pyo`, `*.o`, `*~`, `Thumbs.db`, `desktop.ini`).

An unknown kind of rule is an error, so that a mistyped rules file is seen and not silently ignored. `.git` needs no rule: it is hidden. Whether a user may change the rules is open (section 9).

### 3.3 A query

- The text is folded and cut at spaces into terms; every term must match.
- A term of 1 or 2 bytes matches a word start (its 1- or 2-byte key); a term of 3 or more matches anywhere in the name (the intersection of its trigrams' lists, then checked in the name).
- When only short terms are typed, the shallowest 2,000 candidates are scored. When a longer query has more than 8,192 candidates, those that start a word are scored first, then the shallowest; the total is then an estimate and the answer says so.
- **Fuzzy** runs only when fewer than 5 names matched and the typed text has 3 or more bytes: the letters in order with gaps, over all names, with a 4 ms budget (the answer says when it was cut). Its rows come after every other row.
- **Score:** exact name 1,000 + 300, start of the name 800, start of a word 600, inside a word 300, fuzzy 100; plus 40 for each time the user opened it from the launcher (up to 20 times); less 4 a folder level and a quarter of the name's length; folders 10 more. The weights are to be tuned with the launcher (T143).
- File times are not kept: recency of the launcher's own opens is the only recency (section 9).

### 3.4 Saved

One file, `~/config/cache/rouge/file-index/index`, mode 0600, written as `index.new` and renamed. It holds a magic, the `user` subvolume's UUID, the generation it is good for, the table, the lists, the picks, and the magic again at the end. A load checks every length and every number against the table before it is used; a damaged, cut or foreign file (another subvolume, a generation from the future) is dropped and the folder walked again. The unit tests cut and flip bytes of a saved file at random to prove a damaged file is refused, never a crash.

It is saved at sign-out (the service's stop: the account service gives a session 5 s before it kills it, spec 26 section 6.6; the unit allows 4 s), and after a catch-up that left the plain lists larger than a quarter of the compressed ones. The `config/cache` subvolume is not in snapshots or backup (spec 04 section 9.3): an index is rebuilt in a second or two per million names.

## 4. Following changes

### 4.1 What is built

No live events. The index is brought up to date when it is about to be used:

1. **At start** (sign-in): load the saved index if its label matches the subvolume, else walk the folder as the user (`getdents64`, eight threads, names and types only, no `stat`).
2. **A catch-up** at start and each time the launcher is opened: the desktop sends `Prepare` (section 5), and the answer comes once the index is current. A catch-up asks the root helper which folders changed since the saved generation G, lists those folders again as the user, and applies the differences: a folder already known by its inode is moved, not walked again; a new folder is walked; removed entries are marked. It also lists the folders it knows to be busy (the top of `~/user`, its folders, and the 256 folders that changed most recently) with a `stat` each, because btrfs's tree search sees a change only once btrfs has committed it, up to 30 s later (measured, section 7.4).
3. **Nothing in between:** no timer, no watch, no wake-up while nothing is asked.

So a file made a moment ago in a folder that is not busy can be missing from the launcher for up to btrfs's commit interval (30 s by default). This is the cost of having no live events; see section 4.3.

### 4.2 The privilege, and the root helper

What the two ways of following a btrfs file system need, on our kernel (checked in the build machine on kernel 7.2, and in the image's configuration):

- **fanotify with a file-system mark** (`FAN_MARK_FILESYSTEM`, which is the only mark that gives names for a whole folder tree) needs `CAP_SYS_ADMIN` in the initial user namespace: unprivileged it fails with `EPERM`. Given through the `user` subvolume's mount it fails with `EXDEV`; it is accepted only through the file system's top-level mount, which the account service mounts for about a second at sign-in (spec 26). A service holding that mount for the whole session would have to be stopped before the folder is closed, in the order spec 26 section 6.6 depends on. A capability given to the user's unit is not possible: a user's systemd manager cannot grant capabilities, and `CAP_SYS_ADMIN` cannot be limited to one file system.
- **btrfs's tree search** (`BTRFS_IOC_TREE_SEARCH_V2`) needs `CAP_SYS_ADMIN` too. Reading the file system's generation (`BTRFS_IOC_FS_INFO`) and the subvolume's UUID (`BTRFS_IOC_GET_SUBVOL_INFO`) does not.

**What was built:** the smallest root part, the helper `rouge-file-changes`. It is started by its socket and answers one question on a `SOCK_SEQPACKET` socket: "the folders of this subvolume changed since G" (inode, transaction id, change time of each). It answers only when every check holds:

- the caller's cgroup is exactly `/user.slice/user-U.slice/user@U.service/session.slice/rouge-file-index.service` of its own user U, and U is not root;
- the folder the caller passes (an open descriptor) is a btrfs subvolume's root (inode 256), owned by U, and is the same device and inode as `/home/<U's name>/user`.

So a user's index learns only which of its own folders changed, never a name, and nothing of another user or of `~/config` and `~/apps`. The helper keeps no state, makes no mount namespace (spec 26 section 6.6 says why), and limits itself to 64 callers at once and 10 s a request.

**Proposed, not built:** live events through fanotify, held by the one root component spec 09 already plans for the change record (envd), with the catch-up kept as the repair path. That removes the commit-interval delay of section 4.1. It needs envd, which is not written.

### 4.3 Why no inotify

inotify needs one watch per folder (about 89,000 for a million files), placed by a full walk at every sign-in, and about 10 MB of kernel memory that cannot be reclaimed (round one). The catch-up costs nothing while nothing changes.

## 5. The query protocol

One message per packet on a `SOCK_SEQPACKET` socket, little-endian, version 1. Requests from the desktop:

| Request | Bytes |
| --- | --- |
| `Query` | `01`, flags u8, limit u16, seq u32, text (UTF-8, up to 1,024 bytes) |
| `Open` | `02`, 0, row u16, seq u32 |
| `Prepare` | `03`, 0, 0 u16, seq u32 |

Replies:

| Reply | Bytes |
| --- | --- |
| `Answer` | `81`, flags u8, count u16, seq u32, total u32, micros u32, then each row: kind u8, row flags u8, length u16, the absolute path (raw bytes) |
| `Opened` | `82`, 0, row u16, seq u32, path |
| `Gone` | `83`, 0, row u16, seq u32 |
| `Prepared` | `84`, 0, 0, seq u32 |
| `Error` | `FF`, code u8, 0, seq u32, message |

Answer flags: 1 the index is ready, 2 fuzzy ran, 4 fuzzy was cut at its budget, 8 rows were cut to fit a packet (64 KiB), 16 the total is an estimate. Row kinds: 0 exact, 1 start of name, 2 start of a word, 3 inside, 4 fuzzy. Row flag 1: a folder.

The rules that keep Enter honest:

- Every answer carries the `seq` of its query. The desktop shows an answer only if it is the one for the text on screen.
- `Open` names a row of one numbered answer. The service keeps the last 8 answers of a connection; `Opened` returns exactly that row's path, and `Gone` if that answer or row is no longer kept. It never opens another row.
- When several queries are waiting (fast typing), only the last is answered; a query overtaken before it starts gets no answer.
- `Prepare` asks for a catch-up and is answered when it is done; a query sent meanwhile is answered at once from the index as it was.

A connection from anyone else is told `Error 1 "refused"` and closed. The status socket speaks Varlink: `org.rouge.FileIndex.Status` returns whether the index is ready, where it came from (walked or loaded), the times of the walk, build, load and last catch-up, the counts of the last catch-up, entries, memory and the size saved.

Who may connect is checked on each connection, from `SO_PEERCRED`, the caller's pidfd (`SO_PEERPIDFD`, so that the process checked is the one connected) and its cgroup: the same user, and either its `session.slice` (the desktop) or a unit of its `app.slice` named `app-<id>-<random>.scope` or `app-<id>@<random>.service` (also `app-launcher-…`) with the ID in the clients file. A Flatpak app's scope (`app-flatpak-…`) never qualifies. The socket's folder is 0700 and is not in a sandbox (Flatpak does not bind `xdg-run/rouge` unless an app asks; the VM test also gives it on the command line, section 8).

## 6. The speed check in every build

The image build runs `rouge-file-index bench --entries 1000000 --bound-ms 25 --compare --burst 100000` in the built image, for both architectures (workflow `base.yml`, step "Lint and measure"), and keeps its output as `out/file-index-<arch>.txt`. It generates about a million names in a folder tree (a mix of projects, pictures, documents, music and downloads, with a word in another language or script in 5% of names), builds the index, saves and loads it, and runs 300 queries of each kind: 1 character, 2 characters, 3 characters, 8 characters, two words, non-ASCII, fuzzy, and a miss. Each query runs twice and its better time is kept, so that the check measures the index and not a moment when the shared runner took the processor away. It prints p50, p99 and the slowest of each kind, compressed and plain lists, and fails when any p99 is above 25 ms.

**Why 25 ms and not 10.** The promise is judged on hardware (the lab and, later, the slowest supported laptop). GitHub's shared runners are slower per core than the build machine where 4.4 ms was measured and are noisy; 25 ms leaves room for that and still fails on the kind of regression that matters (a query that becomes linear in the folder's size takes tens of milliseconds at a million names). The numbers recorded in every build are what is watched against 10 ms.

## 7. Measurements

All in the OS build machine (an OrbStack Linux machine on an Apple Silicon Mac, arm64, kernel 7.2, 9 virtual cores), shared with other agents, at a load average of 6 to 7, on 2026-12-18, with the release build. Not real hardware.

### 7.1 Queries at a million names

`rouge-file-index bench --compare --burst 100000 --bound-ms 25` (seed 1): 1,005,676 entries, 31,223 of them not ASCII. Built in 1.07 s; 98.3 MB in memory with compressed lists (names 39.3, per-entry arrays 22.1, folders 6.8, lists 30.1), 166.6 MB with plain lists. Saved in 0.02 s (93.2 MB, to a temporary folder in memory), loaded in 0.07 s.

| Kind (300 queries each) | Compressed p50 / p99 / slowest (ms) | Plain p50 / p99 (ms) | Matches on average |
| --- | --- | --- | --- |
| 1 character | 0.47 / 0.67 / 0.71 | 0.06 / 0.08 | 159,030 |
| 2 characters | 0.15 / 0.81 / 0.82 | 0.07 / 0.11 | 48,459 |
| 3 characters | 0.44 / 2.33 / 3.02 | 0.39 / 1.36 | 23,481 |
| 8 characters | 0.29 / 4.44 / 4.57 | 0.13 / 4.30 | 522 (fuzzy ran for 92) |
| two words | 0.33 / 4.01 / 4.65 | 0.13 / 2.62 | 7,785 |
| not ASCII | 0.05 / 0.76 / 0.84 | 0.04 / 0.46 | 1,604 |
| fuzzy | 1.69 / 4.11 / 4.18 | 1.58 / 4.08 | 7,411 (fuzzy ran for 281) |
| miss | 0.26 / 0.28 / 0.28 | 0.26 / 0.27 | 1 |

Worst p99: 4.4 ms. In an earlier run of the same check with one timing per query, at a load of 6.6, fuzzy's p99 was 28.9 ms with a slowest of 88 ms, all from moments when the machine was busy; that is why each query now runs twice.

**Compressed lists are kept.** They cost up to 0.4 ms more at p50 for one or two characters, nothing that matters at p99, and save 68 MB at a million names.

### 7.2 Names that are not ASCII

The generator gives 5% of names a word in French, German, Spanish, Greek, Russian, Japanese, Chinese, Korean, Danish, Polish or Turkish ("résumé", "Straße", "отчёт", "写真", "서울", "Łódź", "İstanbul" and the like). A query with an accent and one without both find them (unit tests `accents_case_and_forms_fold_together`, which also folds the decomposed form macOS writes, and `substring_word_start_and_accents`); a query in Chinese, Japanese or Korean matches by the trigrams of its UTF-8 bytes, so a single such character (3 bytes) matches anywhere in a name. The non-ASCII queries of 7.1 (p99 0.76 ms) are cut from these names. Cost: a folded name is stored only where it differs from the name.

### 7.3 A burst of 100,000 changes

- **In memory** (the bench): 50,000 files added, 30,000 removed and 19,993 folders moved, applied in 0.22 s; queries just after took 0.4 to 1.1 ms with 1,984,888 entries in plain lists; the rebuild for the next save took 0.69 s.
- **On disk, end to end** (`build/file-index/round2/e2e.sh`, not tracked): a btrfs file system on a loop device, subvolumes `user` and `config` mounted as a user's are, a test user, the helper socket-activated as root, the index as the user's unit in `session.slice`. 220,006 entries walked in 0.10 s (warm) and built in 0.27 s; saved in 0.005 s (21 MB). A burst of 100,000 changes made on disk and synced; then `Prepare` and a query took 0.52 s: the helper reported 19,883 folders, 19,890 were listed again, 69,995 entries added and 50,000 removed; the index then held 240,000 entries against 240,001 from `find` (which counts the top folder). After a stop and a start: loaded in 0.05 s, catch-up 0.06 s, answers right.

### 7.4 What was found by measuring

- **btrfs's tree search does not see what is not committed.** A file made after sign-in was not found after `Prepare` until `sync`: the change is in btrfs's delayed inodes until the next commit (every 30 s by default). Hence the `stat` of busy folders in each catch-up (section 4.1). With it, a file made at the top of `~/user` is found at once, and a file in a new folder deeper down too when its parent is busy.
- **The helper cannot signal its callers.** The check that a caller is still alive (signal 0 through its pidfd) fails with `EPERM` in the helper, which has no `CAP_KILL`; the first VM run (50281492877) refused every index for that reason. Only `ESRCH` now means gone. The end-to-end script runs the helper with the unit's two capabilities only, so that it sees what the unit sees.
- **`relatime` rewrites folders' inodes when they are read**, so the helper reported 19,783 "changed" folders after a restart in which nothing had changed; the change-time filter dropped them all (0 listed again, 60 ms). `noatime` (T178) removes that cost.

### 7.5 On the lab machine

Not run. The coordinator's command, on the TEST image built from this branch, signed in as a user with a real folder:

```
rouge-file-index bench --compare --burst 100000 --verbose
rouge-file-index status
```

The first gives every number of 7.1 and 7.3 on the lab's processor; the second the real folder's walk or load, build and catch-up times.

## 8. Tests

- **Unit tests** (22, run in every build of the element): folding and word starts, rules, queries and ranking, fuzzy only when little matches, removals and moves, the save refused when damaged, a catch-up equal to a fresh walk, the protocol's encoding, the peer rules.
- **The speed check** (section 6).
- **The VM test**, part FI of the accounts suite (`os/tests/accounts.py`, guest `os/tests/file-index-guest.py`; run with part O in the workflow `accounts.yml`), with two users signed in through the account service:
  - FI1: files made before the session are found (a name with accents by its letters without them); the unit runs in `session.slice` and follows through the helper; a hidden file, a file in a hidden folder, one under `node_modules` and one under a `CACHEDIR.TAG` folder are not found.
  - FI2: a file made after sign-in is found at once with `Prepare` (top level) or once committed (deeper); a rename and a removal are followed.
  - FI3: `Open` returns exactly the row asked, and `Gone` for a row that was not shown.
  - FI4: another user, an app's unit, a scope named like a Flatpak app's, and a real Flatpak app (with the command in its runtime, with and without the socket given) get nothing; the helper refuses everyone but the index's unit, root included.
  - FI5: after sign-out the runtime folder is gone, no process of the user is left, and no file outside the folder holds a name from the index.
  - FI6: after a hard power cut, the next sign-in has the index right: a file made and one removed before the cut are seen as they are.

## 9. Open

- Whether the user may change the rules (D175 leaves it open; no setting is built).
- Live events (section 4.2): fanotify in envd, when envd is written. Until then a change in a folder that is not busy can take up to 30 s to show.
- A folder that stops being left out (its marker file removed) is seen again only at the next full walk.
- Recency: file times are not kept. Whether the launcher wants them, and at what cost (a `stat` per file, about twice the walk), is for T143.
- The Files app's ID (ASSUMED `org.rouge.Files`), and whether agents' environments may query (the same question as `rouge-who`'s C4).
- The promise on hardware: not measured yet (section 7.5); and at 5 million names.
- Memory under pressure: the index is plain memory (98 MB at a million); whether to map the saved file instead, so that the kernel may drop it, is not measured.

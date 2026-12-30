# A download is checked again when it is taken over (plan, not built)

Task T1241. Today's two halves are in [the apps service's README](../services/apps/README.md). The first downloads into the account's Flatpak repository, and the second does not check those files again, so it takes the first half's word for their contents. In this plan the first half downloads into a repository of its own, and what is taken from it is checked.

## The three steps

| Step | Network | Writes | Reads |
| --- | --- | --- | --- |
| 1. Download (`rouge-apps-pull`, as now) | yes | the download folder, `~/config/flatpak/download`, and its own temporary folder | the account's Flatpak folder, and what it reads of the system today |
| 2. Take over (new, `rouge-apps-take`) | no | the account's repository | the download folder, the account's Flatpak folder, `/usr` and `/etc` (gpg) |
| 3. Put in place (`rouge-apps-place`, as now) | no | installed apps, as now | as now |

The download folder is beside the repository, on the same disk, so that files can be linked and not copied.

Step 2 is a process of its own, shut in by Landlock like the first. It cannot be the start of step 3, which the person's files are open to. It treats the download folder as untrusted input: it takes no setting, key or path from it, and reaches nothing through it. It begins only when no process of step 1 is left, and the job fails if that cannot be seen: a linked file is the same file under both names.

## What the libraries offer

Flatpak 1.18.6 (`common/flatpak-dir.c`). This is how it installs for a whole computer, with its system helper, which our build leaves out.

| Function | What it does | Reachable for us |
| --- | --- | --- |
| `flatpak_dir_create_child_repo` | makes a repository whose `core.parent` is the real one, so only what is missing is downloaded | no, private to the file |
| `flatpak_dir_pull`, given that repository and `FLATPAK_PULL_FLAGS_SIDELOAD_EXTRA_DATA` | downloads into it, a maker's extra files too | no, private to the library |
| `flatpak_dir_pull_untrusted_local` | takes a build over: the source must sign both its list and its builds; the signature, the app's name in the build, and no build older than the installed one are checked; then `ostree_repo_pull_with_options` | no, private to the library |
| `flatpak_dir_deploy_install`, `flatpak_dir_deploy_update` | put it in place, and check size and SHA-256 of the maker's files again | yes: step 3 runs them today |

The public library has `flatpak_transaction_set_no_deploy` and `set_no_pull`, which the halves use today, and no way to name another repository to download into.

ostree 2026.7: `ostree_repo_pull_with_options` from a `file://` path with `OSTREE_REPO_PULL_FLAGS_UNTRUSTED` and `BAREUSERONLY_FILES`, with `gpg-verify`, `override-remote-name` and `override-commit-ids`, reads and hashes each object that it imports (`ostree_repo_fsck_object`), then links it. An object that the account has already is not imported.

**The patch** to our Flatpak makes two things public:

1. A transaction can be given a download repository. It then pulls there instead, and keeps its cache of the sources' lists there too.
2. A call that takes one build over, `flatpak_dir_pull_untrusted_local` with the commit that is expected. Step 2 names each part of the plan and its commit.

It gets its row in [upstream.md](upstream.md). A source of the image already has to sign both (`rouge-flatpak-remotes`). An OCI source would be refused; the image has none.

Doing step 2 with ostree alone needs no patch for it, but writes Flatpak's checks again in our code. Not recommended.

## When it is stopped

| Stopped | What is left | Next |
| --- | --- | --- |
| in step 1 | part of a download, in the download folder | the same call goes on. After a restart of the computer ostree may begin again (not tried) |
| between 1 and 2 | a whole download there | kept for a day, taken without the network |
| in step 2 | objects in the account's repository that no ref names | taken again; cleaning removes leftovers (not tried) |
| between 2 and 3 | as today between the halves: downloaded, not in place | as today |
| in step 3 | as today | as today |

The download folder goes when the job ends, at `Cancel`, and with the daily cleaning. A `flatpak` in a terminal that removes something between 1 and 2 can take away files that the download counted on. Step 2 then fails, and the job is asked for again.

## Cost

Measured with the `ostree` program alone, on 600 MB in 6,000 random files served on the same machine. So it shows the parts, not Flatpak or our service.

| | arm64, btrfs, ostree 2026.4 | x86_64, ext4, ostree 2024.5 |
| --- | --- | --- |
| First download, into the account's repository (today) | 6.4 s | 8.9 s |
| The same into a repository of its own | 6.5 s | 8.7 s |
| Taking it over, each file hashed | 1.0 to 1.1 s | 0.8 s |
| Disk for taking it over | 1 MB: linked, not copied | 1 MB |
| Taking over an update of 300 files (30 MB) | 0.2 to 2.3 s | 0.1 s |

- **Differences (static deltas) work** into a repository of its own, from the build that only the account has: 15.1 MB downloaded instead of 30.0 MB, the same as today, on both.
- **The bytes downloaded and the disk at the peak are the same as today.**
- **A download that was killed goes on:** after 555 of 600 MB, the second try downloaded 46 MB (x86_64: 412, then 190).
- Refused, on both: a changed file, no signature, a signature by another key that the download's own settings name. The same changed file without `UNTRUSTED` is accepted.
- Timings of one machine vary with its load: one arm64 run took 16 s for today's download and 5 s for the new one. The files were still in memory when they were hashed.

Not measured: a slow disk, memory, and a runtime of several GB (at the rate above, about 2 to 3 s for each GB, in the step that shows `installing`).

## Order of building

Each test is run once without its change and must fail there.

| Step | Test | Red without |
| --- | --- | --- |
| 1. The take-over call and its Rust binding | a changed byte, a missing signature, another key, another commit than expected, changed settings in the download: each refused, the old build stays and starts | `UNTRUSTED`, `gpg-verify`, or the commit's comparison |
| 2. The download repository in a transaction | after step 1 nothing under `repo`, `app` and `runtime` has changed | the new setter |
| 3. Step 1's Landlock narrowed to the download folder | a write to `repo/objects` is refused | today's rules |
| 4. The third unit, then step 3 | on the image: install, update by differences, a translation added to an installed runtime, a maker's extra file, a 32-bit one; a cut in each step; step 2 does not begin while step 1 lives | the check for that |
| 5. Cleaning | the download folder is gone after a job, a cancel and a day | the cleaning |

The second row also has to show that nothing else of a transaction writes to the account: its locks, its settings for a source, its cache.

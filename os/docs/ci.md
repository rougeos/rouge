# The OS on GitHub Actions: working notes

How to get a run of the OS workflows, how to wait for one without spending the shared API budget, and what GitHub's cache holds. The rules behind these notes are in [AGENTS.md](../../AGENTS.md) (CI concurrency, the Actions cache, the API budget); the run itself, and what was cut from it, is in [spec 08](../../specs/08-base-build.md) section 4.4. The workflows are listed in [os/README.md](../README.md).

## Waiting for a run: `os/tools/ci-wait`

```sh
os/tools/ci-wait latest [BRANCH] [WORKFLOW]    # the newest run (default base.yml, current branch)
os/tools/ci-wait status RUN_ID                 # its state; once ended, one line per job, result and minutes
os/tools/ci-wait wait RUN_ID [--max-minutes N] # waits, then prints as status does
os/tools/ci-wait wait RUN_ID --rerun           # starts the failed jobs again, then waits for that attempt
```

It asks GitHub for nothing by itself: all agents read one answer, the hundred newest runs, kept in `build/github-runs.json` of the main checkout and asked for again when it is a minute old (`kit/tests/tools/github_runs.py`, T918). Only the jobs of an ended run cost a call, once for everyone. So any number may wait, and none needs a loop of its own; `latest` may miss a push of the last minute. A call that fails prints `not known` and is never read as finished or failed; when GitHub refuses calls, the wait says until when and goes on. A wait takes the attempt that is newest when it starts: only an answer asked for since then ends it. GitHub can answer with the earlier attempt's result for a while after `gh run rerun` (three wrong readings, T2110), so start a rerun with `wait RUN_ID --rerun`: it runs `gh run rerun RUN_ID --failed`, looks a minute later whether the attempt's number has risen, asks once more if not, and then says that it was never queued (exit 3). Exit status: 0 passed, 1 failed or cancelled, 2 not ended yet, 3 not known. Do not use `gh run watch`, which asks every three seconds. Run `wait` as a background job and go on with other work: a run takes about 40 minutes.

## An agent's own short job: `os/tools/hosted`

A service's tests, a small build, a small virtual machine: on a hosted runner, many at once, instead of the one line on the owner's Mac (T2606).

```sh
id=$(os/tools/hosted start base/x -- 'cd os/services/answers && cargo test --locked')
os/tools/hosted wait "$id"       # the output once it has ended; exits with the command's status
os/tools/hosted status "$id"     # also: log, stop, list, and run for start and wait in one
os/tools/hosted start --setup vm --image RUN_ID base/x -- '...'
```

- **It is public**: the command, the output and the files, from the moment it runs. Never in one: a secret, a personal detail, a path of someone's machine. A repair of a security fault that is not out yet does not go there, nor its branch or its words. The tool refuses `main`, a home folder's path, a private key or a token, packed ones included. That catches slips only: what a command prints is public.
- **A trial, not a check.** Nothing lands on a green one.
- Push the branch first (`[skip ci]`). It must hold `.github/workflows/os-job.yml`, so merge `main` once if it does not.
- The command runs at the repository's root, on the runner itself (systemd, a user manager, `sudo`), with `$CI`, `$OS_JOB_FILES` (files written there come back in `build/hosted-jobs/ID/files`, up to 500 MB) and nothing else of the runner's variables. It has 45 minutes.
- x86_64 (with `/dev/kvm`) unless `--arm64`; `--both` only when both are wanted, since runners are shared. An arm64 runner has no `/dev/kvm` (seen 2026-12-29): virtual machines go to x86_64.
- Rust is the version the elements build with; `--rust runner` takes the runner's. `--setup vm` installs QEMU, swtpm and the disk tools; `--setup disks` the file system tools.
- `--image RUN_ID` puts that base run's `image-x86_64` (or `image-aarch64`) artifact in `$OS_JOB_IMAGE`, so a virtual machine needs no build: load it (`os/tools/load-image`), seal it with throwaway keys (`test-keys`, `seal-image`), install it (`make-disk-subvol`) and start it with `os/tools/vmtest.py`, about 6 minutes in all.
- Runners differ in speed: compare no figures from them.
- The workflow reads only, holds no secret, and no step of it uses the Actions cache. Its command has `sudo` on a runner that is thrown away, so this is no wall against a command made to get round it: no step after the command may ever get more than reading. The words, refusals and reading of a run are `kit/tests/tools/remote`'s; `os/tools/hosted self-test` (in `check-sources`) holds the refusals and reads the workflow.

## Getting a run on a work branch

`base.yml` runs on pushes to `main`, on pushes to a work branch (`base/<name>`) and on pull requests; `accounts-root.yml` runs on the same pushes when they change `os/accounts`, `os/metadata-room`, `os/disk-views`, `os/peer` or that workflow. A branch adds nothing to a workflow to get its runs (until 2026-12-24 each added its own name to the push trigger, which was the largest single source of merge conflicts, task T1389).

**So a push to any `base/` branch whose head commit names no job runs everything.** Agents push once, when the work is ready, and otherwise say what they want:

- A commit that needs no build carries `[skip ci]` in its message.
- A push that needs only some jobs names them in its head commit's message ("Naming the jobs a push wants", below).

A new push to the branch cancels the branch's run in progress, tests included. A cancelled run can leave an empty or partial cache entry behind: check the branch's entries after one (`gh api 'repos/rougeos/rouge/actions/caches?ref=refs/heads/base/<name>'`). On `main` a run in progress is never cancelled, and since 2026-12-21 runs there go one at a time with at most one waiting: a push that arrives during a run waits for it, and a newer push replaces the one that waits (GitHub shows the replaced run as cancelled; the run that follows covers its changes). A push that changes only Markdown under `os/` starts no run, on any branch. The reasons and the measurement are in the workflow, above its `concurrency:` block.

A branch's runs restore `main`'s cache entries and save their own (below); a branch never saves a second copy of the freedesktop-sdk artifacts that `main` already holds.

## Naming the jobs a push wants

A push to a work branch runs every job (about 70, 45 to 60 minutes; a full run of `main` ran 78 in run 52484587034, and a branch leaves out those that publish) unless its head commit's message names the jobs it wants, with words in square brackets anywhere in the message (task T327):

| Word | Runs, beside the x86_64 image (which always runs) |
| --- | --- |
| `[integrity]` | the integrity tests (`integrity.yml`, both halves) |
| `[integrity:T1,tamper-2]` | only those integrity tests or groups (`os/tests/integrity_groups.py`); an unknown name fails the run at its first job. NW0, a measurement of 15 minutes that judges nothing, runs only when it is named here or in a run by hand (`only=NW0`), never in a full run |
| `[updates]` | the update tests (`updates.yml`) |
| `[accounts]` | the accounts tests (`accounts.yml`) |
| `[web-engine]` | the web engine's jobs (`web-engine.yml`) for both architectures, and the aarch64 image that the second one needs; without the word they run only when their files changed |
| `[lint]` | the lint and measurements of the x86_64 images (of both architectures, with `[aarch64]`) |
| `[aarch64]` | the aarch64 image and its lint |
| `[image]` | nothing more: the x86_64 images alone (the TEST image, and the product images' job) |
| `[all]` | everything, as with no word |

Words add up: `[updates] [accounts]` runs both. With no word, everything runs, so a forgotten word never gives a green run that tested less. A word the plan does not know changes nothing and shows as a warning on the run; a word that only talks about these jobs is written without brackets. `[dev]` keeps its meaning (the dev image's jobs, rehearsed on the branch, [install.md](install.md)); alone it names no job and everything runs, and with other words it adds what the dev jobs wait for (both images and both lints). On `main`, on pull requests and on runs started by hand the words do nothing: every job runs, and the lab and dev tags still wait for all of them.

One job runs whatever the words say, and says a fault in the run's first minute: `lint (sources)`. It has every check that needs no image: the service units and users as the repository holds them ([service.md](service.md), "What the build checks"), the lists every element must be in (`os/tools/own-elements check`), and the tools' own tests. They are listed in `os/tools/check-sources`, which the job runs, and the lint job after the images runs it again: before a push of an OS branch run `os/tools/check-sources`.

The run's first job, `plan`, decides (`os/tools/ci-plan`, its self-test first) and writes a table to the run's summary: each job, whether it runs, and why (`skipped: the head commit names [integrity] only`). A selective run also says so in a notice. Before pushing, `os/tools/ci-plan show refs/heads/base/<name> push "<message>"` prints the plan a message would give. After a change to a workflow, run `os/tools/workflow-step-length` too: GitHub starts no run for a workflow with a step script over 21,000 characters.

A selective run is a way to iterate, not a verdict: **the last run before a merge is a full one** (no word, or `[all]`), on the head commit that is merged.

**A full run on a branch does not publish, so it does not try it.** Sealing and signing with the development keys and moving the tags run on `main` only; a branch rehearses them with `[dev]`, by the same scripts with throwaway keys (`os/tools/dev-seal-keys --throwaway` and `dev-seal`; `dev-publish`, read back by the image's policy and by `os/tools/update-look`). So a branch that changes how the image is sealed, signed, tagged or put on a disk (`os/tools/seal-image`, `dev-publish`, `dev-tag`, `dev.yml`, `dev-seal.yml`, the sign and tag jobs of `base.yml`, the installer's disk) also has a run with `[image] [dev]` before it lands, beside the full one if need be on a branch of its own. The case: on 2026-12-27 two green landings in a row published nothing. One stopped at a check in the sealing, the next because the index of images with zstd layers could not be signed (main's runs 52084267186 and 52099913886).

A push starts a run only where it changes a file that `base.yml` watches. An empty commit that names jobs starts none.

One exception, since 2026-12-22 (asked by the desktop coordinator after a one-file fix to a session test cost a second full run of 50 minutes): **a fix to a test's own code after a full run that was red on that test only.** When the full run on the branch failed in one test group and nowhere else, and the commit after it changes nothing but that test's code under `os/tests/` (the OS coordinator reads the diff: no helper another group calls, no element, no file of the image), the fix is pushed with that group's word (`[integrity:graphics,play]` for the G tests) and the merge is made on the two runs together: the full one for everything else, the selective one for the fixed test. Such a run builds no new image (every element comes from the cache) and runs 8 jobs (`plan`, `lint (sources)`, the x86_64 image, `cache housekeeping`, and the integrity call's plan, two groups and verdict) where a full run of a branch has about 70; measured on two branches of 2026-12-21, 29 and 39 minutes against 50 to 76. `main`'s own run after the merge is full and is what moves the tags, so a mistake in this judgment costs a red run on `main`, never a published image. The same holds for two groups (2026-12-24, T1110): each failure is explained by a fault in that group's own test, each fix changes only that test, and the push names both groups. Three or more, or one that is not explained, is a second full run.

## The x86_64 product images, in a job of their own

On x86_64 the image job composes the TEST image and the sealing tools only; the job `image-products-x86_64` composes the product images (`rouge`, and with our kernel `rouge-nvidia`), and uploads them under the same artifact names as before (`image-product-x86_64`, `image-nvidia-x86_64`, task T320). So the tests that boot only the TEST image start sooner: in branch run 50928416078 the image job took 13.4 minutes, and the products job's build 8.6 (the two images one after the other, 3:04 and 3:40, and their layers). Since T1491 the job builds two elements at once, so the two images are composed side by side.

- When it runs. It starts with the run, restores and imports freedesktop-sdk's entries while the image job builds (about five minutes in run 50928416078), then waits for the image job's step "Check the saves and prune older entries of GitHub's cache", asking the API once every 20 seconds with the job's token. A failed image job fails it. Then it restores our entries (a few seconds) and freedesktop-sdk's entries saved in this run, if any, and builds. Started after the image job instead, it ended 17.3 minutes after it (run 50928416078). The wait reads the image job's name and that step's name: renaming either means changing the step "Wait for the image job's saves".
- Nothing is built twice. The TEST image's stack holds the product and Nvidia stacks, so the product images need nothing the TEST image does not, but their own layers. The products job restores the entries the image job has just saved, under the same keys, and its step "What was built here" compares the keys of what it built (its build logs) with the TEST image's and warns, "Built twice", about any element the TEST image also uses. `oci/stack.bst` is in our elements' entry for this reason. In run 50928416078 it built 9 elements, none of the TEST image's.
- What waits for it: the x86_64 lint (and so the job `dev-seal` and the dev disk after it), and the integrity groups that boot a product image. Those are a second call of `integrity.yml` (`integrity-product`, half `product`: the groups `product` and `credentials`); the first call (`integrity`, half `test`) starts with the TEST image. Each call has its own verdict; the second's report is `report-integrity-products-x86_64`. `os/tests/integrity_groups.py` puts a group in the product half when a test of it needs `product` or `nvidia`.
- The dev tag requires the products job and both integrity calls (`os/tools/dev-tag`; its self-test also checks that `base.yml`'s tag job needs every job of the rule).
- On a selective push, the products job runs with `[image]`, `[lint]`, `[dev]`, or an integrity test of the product half.
- When a run saves no cache entry (a pull request, or `own-cache` off by hand), the image job composes the product images as before and the products job does nothing. aarch64 is unchanged: its image job composes both, and is not on the run's critical path.

## Before a push: try it on a running image, in seconds

A base run takes about 45 minutes. It is a verdict on a finished change, not a way to find out whether a unit file or a script works. Try those first on a running image, on the Mac, with no image build:

- `os/tools/mac-vm` ([mac-vm.md](mac-vm.md)) starts our aarch64 TEST image in about 16 seconds, with a screen and SSH. Give yourself a VM of your own: `MAC_VM_DIR=<main checkout>/build/mac-vm-<task>` and `MAC_VM_SSH_PORT=<a free port>` for `make RUN_ID` (a green base run on main) and every later command.
- `/usr` is read-only, but most of what a change adds can be put beside it: system units in `/run/systemd/system`, user units in `/run/systemd/user`, drop-ins in the matching `.d` folders, scripts and programs anywhere under `/run` with the unit's `ExecStart` pointing at them, then `systemctl daemon-reload`. A test's guest-side steps can be run by hand over SSH.
- What this does not show: anything in the initramfs or the kernel, anything sealed (the composefs digest, the UKI), x86_64-only behaviour, Secure Boot. Those need the run.

Where this comes from: on 2026-12-18 the session brick (T208) took three base runs for three faults of a few lines each (a missing library in a test's Flatpak runtime, a shell pipe that failed under `pipefail`, a unit's state read after it had been garbage-collected). Its agent's own verdict was that this loop would have caught all three, and that two of them, being in test scripts, could also have gone through the one-job loop below.

## A change to the test scripts alone: one job, not a whole run

The cuts around marking a start good (T2433) are a test by hand, on any Linux machine with root, the `nbd` module and `mkfs.vfat`, in about 4 minutes: `sudo python3 -B os/tests/entry-cuts.py`.

A fix that touches only `os/tests` does not need the image built again. The accounts workflow, started by hand, takes its scripts from the branch it is started on and its image from the base run it is given:

```sh
gh workflow run accounts.yml --ref base/<name> -f run-id=<a base run that built this image> -f mode=full -f 'parts=["O"]'
```

The updates workflow is started the same way (`gh workflow run updates.yml --ref base/<name> -f run-id=<run> -f fail=false -f 'parts=["I"]'`), but only once the base run it names has ended: on a branch without the commit "Updates by hand: parts started on a base run no longer cancel that run's own" it cancels that run's own updates parts.

Commit the fix with `[skip ci]` so that the push starts no base run. `parts` is a JSON list of the full test's jobs (`O` and `O2` hold the ordinary tests and the parts of the services tested with them; `CDE-C`, `P-kill-1` and the others are the stress test's). One job takes 20 to 40 minutes against about 45 for a base run, and uses one runner instead of twenty. It holds only while nothing that goes into the image has changed since that base run; the proof before a merge is still one green base run on the head commit. First used on 2026-12-18 (run 50325519871, after a branch had spent three base runs on faults in its test script).

## The accounts jobs after a build

After a base run's build, `accounts.yml` runs ten jobs side by side, each booting its own machines; the run's accounts verdict waits for the longest. Which part runs in which job is the table in `os/tests/accounts.py` (`TABLE`), with each part's time. A job is kept at about 15 minutes, of which 5 to 7 are preparation (the image loaded, sealed and installed): a new part goes in the shortest job, or in a new one. Two parts are longer than that alone and are not split: P-power (13 minutes) and FP (11).

With `mode=full`, `O` and `O2` run every part that writes no stress line, and the long stress parts are split over several jobs (`FULL_SHARES`), so that each of the 24 jobs ends within 50 minutes of its 75. The full counts are run by hand, at least before a change to the account service that touches how a folder is opened, closed or re-keyed lands. Asked for by name (`parts=["CT"]`, `["HC"]`, `["GB"]`), a part runs alone. The verdict requires a stress line from each stress part that ran, and a result for each test ID of every other one (the same table).

### No request may become slow

The account service writes the time of every request to its own log. Every part of the accounts tests reads it on every machine, before each planned stop, and fails (`RT-<part>`) when the slowest request of a kind passes its limit, when a kind has no limit, when a request began and never ended, or when no time was read at all. The limits, with what was measured, are in `os/tests/request_times.py`; the summary of the run's verdict job has one table over all the jobs.

- What a test did to a request itself (held it, killed the service, cut the power) is left out by name, and counted in the table.
- A test that makes a request wait on purpose gives the condition a name (`condition` in `accounts-guest.py`), and the condition a row of its own with its reason, rather than a wider limit for all.
- HC makes an account, signs in, changes the password, signs out and wipes it: just after another commit of the partition began, beside heavy writing, on a nearly full partition, two accounts at once, and right after a start of the machine and of the service; and a person signs in and out while many passwords are tried at once (HC7, T1178). Each request says what shows that the condition held.
- Not read: the sign-out of everybody at a shutdown, whose line goes with the machine.

### No start, sign-in, sign-out, restart or shut-down may become slow

Every machine of the image tests times itself, so no test starts one for this (task T1136). The times are read from outside, where a person would see them: on the console, and for the desktop on the screen. Each group fails (`PT-<group>`) when one wait passes its limit, and prints one table of all it saw.

| Wait | Limit | Seen on hosted runners, slowest |
| --- | --- | --- |
| Start, from power on to the login | 30 s | 23.1 s; 6 to 9 s of it is the test machine's firmware |
| Start, from the kernel's first line | 18 s | 15.0 s of 280; 10.6 s in the middle |
| The start that makes the test account: a disk's first, or the next one where the first was cut short | 28 s | 19.5 s |
| Restart | 35 s | 26 s, with a program that ignores the order to end |
| Shut-down | 10 s | 7.4 s |
| Sign-in to the desktop | 10 s | 3.8 s |
| Sign-out of the desktop | 5 s | 0.5 s |

- A shut-down that hangs fails. So does a test that stops a machine without ordering a shut-down, unless it says why (`cut`).
- A wait over its limit keeps the screen's pictures with the report.
- Each part that judges times also says how fast its machine was (task T1679), in its evidence, beside each time over its limit and in its times file (`host`): the seconds a fixed piece of computing took before and after the part's tests, and the share of the time between that the machine's host took away (steal). No limit moves and no verdict: a slow machine's part stays red. Its words are how many times the usual time the machine took (`USUAL` in `os/tests/request_times.py`, read from hosted runs).
- A start over its limit says where it stood still (task T2089): each stretch of a second or more in which its console said nothing, with the line before it and the line after it. A time over its limit also has the slowest small write to the disk under the machines in those seconds.
- The limits and their reasons are in `os/tests/person_times.py`. `lab/person-times.sh` reads the same waits on the test PC: a sign-in took 2.7 s there on 2026-12-24, a sign-out 0.5 s, a shut-down 0.3 s and a start 15.9 s, 9.6 s of it firmware.

## The account service's root tests

The image's build runs `cargo test` for the account service, and that leaves out the tests that need root, dm-crypt and btrfs: they are listed as "ignored", so a green base run says nothing about them (found on 2026-12-23, task T617; until then they had run on one build machine only).

`environments.yml` runs the tests of `os/services/environments` that start real programs and count on time (`tests/session.rs`), on both processors, when a push changes that service or `os/peer`. The image's build leaves those out: on its busy machine they stopped a whole image now and then. A run of its own too, so a merge reads it.

`accounts-root.yml` runs the ones of `os/accounts/src/space.rs` on hosted runners when a push changes `os/accounts` or one of the other paths it watches (above). It is a run of its own beside the base run, so a merge reads both. The kernel and the tools are the runner's, not ours.

Its jobs run side by side, one test at a time in each. The longest tests are named in the workflow (`ALONE`) and have a job each; every other test, a new one too, is in the part `others`. A name there that is no test fails the run.

| Part | Its tests, measured (run 51489069485) |
| --- | --- |
| `others`, 35 tests | 471 s |
| `two_folders_share_and_hand_back` | 692 s |
| `a_full_partition_cannot_reach_an_open_folder` | 560 s |
| Each job's setup, the build included | 47 s (run 51377534470) |

The runners differ: another run (51388073962) took 576 s (31 tests then), 805 s and 426 s.

The 15 others (8 in `folder.rs`, 6 in `session.rs`, 1 in `record.rs`) do not run there yet.

## The integrity graphics job

The group `graphics` (`os/tests/integrity_groups.py`) boots its own machines for G1, G3 and G6; the group `play` for G7 (the play set of the dev/TEST image, the desktop's gate), in a job of its own since T1491. A new step in G7 says what it adds here. The times below were measured when the four ran in one job.

| Job, or step | Measured |
| --- | --- |
| `integrity graphics (x86_64)` | 16.3 min (base run 51002066856); 22.0 min with G8's opens, G9 and G10 (base run 51231885539); 14.3 min with G8's cold start too (base run 51263598847) |
| G32, recorded from G3's machine after G24 (T2057): two connections as the portal's front end makes them for apps, a second source, the session manager started again, the person's yes and no to the cameras; the sound servers are started again before it and after it | 5 s in a virtual machine on a Mac (aarch64); G32 prints its own time |
| G39, recorded from G3's machine after G36 (T2299): two apps and a made-up microphone with a tone; the question, its yes and a no, Settings' no and yes, one connection over a yes and a no, the answers' service held back for about 14 s, a new session manager, a computer with no microphone and one with one device for both, the rule itself with made-up events, both services masked, and at the end the same without the rule; the sound servers are started again four times | 100 s in run 52370588840; G39 prints its own time (`seconds`) |
| G47, recorded from G3's machine after G36 (T2423): the screen reader's voice: English, German and Korean spoken into an output and recorded, twelve short lines in a row, the server's unit and modules, and no server started by a client (os/tests/voice-guest.py) | about 40 s in a container on the build machine (aarch64), not yet run on an image; G47 prints its own time (`seconds`) |
| G48, recorded from G3's machine after G47 (T2423): the screen reader started by its unit speaks a window of the test through the speech service, after that service was killed and after its own unit was restarted; killed, it ends whole (os/tests/reader-guest.py) | about 45 s in a container on the build machine (aarch64), not yet run on an image |
| G50, in the setup group (T2650): sound and voice at first setup and at the sign-in screen only while asked, then a person's own (os/tests/screen-voice-guest.py): one start, an account made, a sign-in. Also adds to G47 an app that asks for the voice, installed and looked from | 151 s on a hosted x86_64 runner (trial run 52614270285, not the integrity job) |
| G52, in the setup group (T2944): Apps' setup program walked by the machine's keyboard on a computer with no account, with no network and with a cable, then each started again (os/tests/setup-walk-guest.py): two computers, four starts. No existing machine with no account could carry it: each of those makes its account another way | not measured on an image yet; estimated at 8 to 12 minutes. If the setup group's job then passes 15 minutes, G52 gets a group of its own |
| G53, in the questions group (T2950): an app's Open and Save answered by Files, in a sandbox and outside one (os/tests/dialogs-guest.py): one start, an account made, a sign-in, the tests' Flatpak app, about thirty dialogs worked with the keyboard; 3072 MB | 383 s in a virtual machine on a Mac (aarch64), 68 s of them before the first row; two rows wait about 18 s each for the app to hear that Files stands still |
| G24's last row (T2477): which output is taken by itself, with a made-up sound card (os/tests/sound-choice-guest.py) | 3 s on the build machine (aarch64) |
| G7's console switch (T443): a switch to the text console and back, read by ours' control socket, its picture, the scanout and its journal | 13 s, of which 5 s are the switch's own waits (base run 51002066856); 41 s when ours does not come back, its reads timing out (base run 50995311478) |
| G8, recorded from G7's machine (T519, T557, T633): Files' files before the session, its unit at sign-in, `gio mime` and `gio open /usr` (refused, no window), two Activate calls and the opener's start, its stop with the session, in the next session `gio open` of a folder in its Home with the window's saved row, and at that session's end (after G10) a cold start by the bus with its two launch trace lines printed | the cold start 2 s (base run 51263598847); the rest not measured yet: by its waits, about a minute when Files answers (10 s of them for the refused open), and at most about 6.5 minutes when it does not (60 s for its name at sign-in, 30 s for its window, 15 s for its stop, 60 s for its name in the next session, 30 s for the open's window, and for the cold start 15 s for the stop, 30 s for the window and 30 s for the trace lines) |
| G11, recorded from G7's machine in its first session (T675): the picture helper as the signed-in user, its answers and errors, a probe in each decoder's place, a unit that forbids sandboxes, and what is left once a request ends | about 2 s of checks, and the script's way in by the serial console |
| G13, recorded from G7's machine in its first session (T896): who may set the keyboard's light, ten calls on the system bus | not timed apart: the whole group with G7 alone, G13 in it, was 244 s of tests (base run 51381556377) |
| G51, recorded from G7's machine in its first session (T2960): who may change the computer's time zone, name, language and keyboard: the person at the screen, the same person as an administrator, somebody with no session (os/tests/computer-rights-guest.py) | not measured on an image yet |
| G16, recorded from G7's machine in its first session (T897): the networks, asked for by the signed-in person and by an administrator who types the right password: six calls and each of NetworkManager's rights, with polkit's agent beside each; 5 s of listening to the bus while root turns a virtual radio off and on. And, in its second session, what a sandboxed app hears from the portal | not measured on an image yet; 11 s in a container, without the radio |
| G8's temporary folders (T657): two apps more, each `app-*.service`'s `TMPDIR` and folder read, the two stopped | 3 s, of which 2 s are its own wait (base run 51275291637) |
| G8's folders of an app of the image (T756), after G10: the launcher alone, then the apps that run | 3.0 s and 4.3 s (base run 51465745011) |
| G8's comparison (T704): Files as main last published it fetched from the registry before G7's machine starts, then as many starts of it and of the image's own as fit in two minutes (five at least, forty at most), taking turns, after one uncounted start of each | 84 s for forty starts a side, and 5 s for the fetch (44 MB), on a runner (run 51388144426) |
| G7's step on the launcher (T972): Command-Space on the VM's keyboard, Escape, `files` and Return, then Command-Space twice; the time from the key to the panel's first frame is printed, not judged (no graphics card) | not timed apart: G7's machine with it, G8's step on the session and G15 was 441 s and 375 s (base runs 51492199995 and 51504923165) |
| G8's step on the session (T1032): the compositor killed four times and Files back each time, a launch, then one kill with a copy of the unit that lacks its two lines | 13 s, of which 6.4 s for the four kills and the launch (base runs 51492199995 and 51504923165) |
| G12, recorded from G7's machine (T657): what an app of the image starts: a Flatpak app, a file handed to it, Podman, and a viewer and an editor each opened with a file by the framework's opener (T844) | 1.5 s for the first step; the viewer and editor not timed on an image yet; the rest not measured by itself. G7 to G10 and this together 251 s, before the picture helper's G11 (base run 51338353759) |
| G46, recorded from G7's machine in G8's second session (T2055): web links from the tests' Flatpak app, opened after a press on the VM's pointer and not without one, with two stand-in browsers and with none; and an app's own kind of link, with two apps that declare one | 167 s on a hosted x86_64 runner with the rows for a caller that ends at once (T2812; 107 s before them, with the rows for an app's own kind of link, T2597); G46 prints it |
| G14, recorded from G7's machine in G8's second session (T882): the picture of the song that plays, for a made-up player outside a sandbox and one inside the tests' Flatpak app, web addresses against a server and a name server of the test's own, the unit's limits, crashes, 60 songs one after the other, 300 connections at once | 36 s (base run 51511654341), of which 12 s are the socket's wait after the connections; the web rows took 9 s of their own in a container on the Mac (2026-12-31) and have not run on an image |
| G10, recorded from G7's machine in G8's second session (T591): the tests' Flatpak app made and installed, its sandboxed Activate to Files refused with Files running and with Files stopped (the bus starting it), 75 s for what that start does, then the session's own Activate | 100 s, of which 8 s make the repository, install the app and write the grant, and 75 s wait after the second refusal (base run 51231885539); at most about 3 minutes more when Files does not answer (10 s of readings for each state, 15 s for its stop, 30 s for the last window) |
| Notes in G7 (T2853): opened from the launcher, a new note, words typed on the VM's keyboard, closed, opened again and read, then its data folder removed | not measured on an image yet: two starts of an app and about 15 s of fixed steps, about 30 to 60 s; at most about 7 minutes of waits when nothing answers. G7 keeps the time in its evidence |
| Terminal in G7 (T2866), after Notes: opened with no environment and closed; dev mode on and an environment made with `rouge-env create`, its image (bash, cat, sleep, stty) built in the machine; a session, typed commands, the window resized, closed and opened again; another app asking for its socket; all of it removed again | not measured on an image yet: three starts of an app, one of an engine and about 300 typed keys at 40 ms each, about 2 to 3 minutes; at most about 20 minutes of waits when nothing answers. G7 keeps the time in its evidence |
| G15, recorded from G7's machine at the end of G8's second session (T899, T1620): the power modes with nothing to drive and with a processor's files made for it, who may change them, a sandboxed app, a switch to the text console and back, a charger, a processor that comes back, a kill and a two-mode profile | 10 s for the parts before T1620, of which 5 s are its own waits (base run 51388618222); not timed since |
| X1 to X3, recorded from G7's machine at the end of G8's second session, after G15 (T919): two stand-in X11 apps, each with its own server, and the starts that must give none | About 18 s on a hosted runner (x86_64, run 51953769831). At most about 3 minutes more when no server comes (each wait is 20 s) |
| G9, recorded from G7's machine (T571): kit-system as installed, then its power and sound families as the user | not measured yet; by its waits, a few seconds when it answers, and at most about 20 s when it does not (5 s for its lines and 3 s for its end, per family) |
| G7's end (T1806, T1796): the tests' Flatpak app open behind Files at the sign-out, a second sign-in and session start, the app back with no press, then Control with W closes Files' window | 13 s from the second sign-in to the step's end (run 52052325735, where the job `integrity play` took 19.5 min); G7 prints it. At most about 3 minutes of waits more when nothing comes back |
| DL1 to DL5 (T245, T701, T1240), on one machine of the group `memory`: the repository published twice with throwaway keys, the TEST app installed and opened, four updates and a rollback, the sign-in script's repairs and 24 kills, then the TEST app and an ordinary one beside it looking for the person's folder and a file opened through the entry (DL4) | 137 s, its machine's start and stop included: 31 s to publish, 13 s to install and open (DL1), 46 s for DL2, 12 s for DL3, 2 s for DL4; DL5 came later and is not in it (base run 51338353759; the job `integrity memory (x86_64)`, 14.6 min) |

## By hand, with an image for the lab

The job `dev-seal` (sealing with the development keys, the `rouge-lab` package and the lab disk) runs on `main`, or when `base.yml` is started by hand with `dev-seal`:

```sh
gh workflow run base.yml --ref base/<name> -f dev-seal=true
```

The other inputs keep their defaults (`kernel=rouge`, which the job `dev-seal` needs; `own-cache`, `integrity` and `accounts` on). The image is pushed as `ghcr.io/rougeos/rouge-lab:<commit>` as soon as it exists, before the tests (that tag names a commit, not a verdict). No moving tag and no version tag is written under `rouge-lab`: the lab disk follows `rouge-dev:latest` on `main` and its own commit's tag on a branch. So a lab machine on a branch is pointed at the commit's tag (`lab/update.sh ghcr.io/rougeos/rouge-lab:<commit>`; [lab/README.md](../../lab/README.md)).

## The version of a run (D194, task T325)

The job `plan` computes the version of the run's commit, `1.<its committer date in UTC>.<the commits reachable from it>` (`os/files/update/rouge_version.py of SHA`, after the helper's self-test), and passes it on as `needs.plan.outputs.version`. The checkout is one commit deep, so the step first fetches the commit's history without trees or blobs (`git fetch --filter=tree:0 --unshallow origin SHA`) and prints how long that took in the run's summary; it never calls GitHub's API. Every run has a version, a branch's too, but only `main` publishes anything.

Who uses it:

- The jobs that seal an image for publishing pass it to `os/tools/seal-image` as `SEAL_VERSION`: the job `dev-seal` (`dev-seal.yml`: `rouge-lab`, and so the x86_64 half of `rouge-dev`), the dev job's aarch64 image (`dev.yml`, and on a branch the rehearsal's x86_64 stand-in) and the variant job. The label is written into the image's config after its layers, so no build step or cache key depends on it; the same version goes into the signed boot image's `os-release` (`VERSION_ID`, which titles the boot entry). The images the tests seal for themselves are unversioned, except the update tests' parts MS and R (made-up versions, checked by R1); part B also makes four copies of its images with made-up version labels for B7 (task T265, stage B), after sealing (`make-variant.py --label`: only the config and manifest differ).
- The job `dev tag` passes it to `os/tools/dev-tag`, which tags `rouge-dev:<version>` on a run of `main` with every job passed, before it moves `latest`; and to `os/tools/dev-publish release`, for the Release's title (`rouge-dev YYYY-MM-DD.N`) and notes. On a branch, `dev-tag check` prints `version_tag=would write ...`, and a `[dev]` run rehearses the version tag in the runner's registry and checks that it holds the index.

A version names a build: a tag already written is never moved, so a second run of the same commit leaves the first one's version tag where it is.

## The TEST/dev image's signature (task T1546)

A computer with the TEST/dev image takes from `ghcr.io/rougeos/rouge-dev` only what is signed with a TEST key whose certificate one of two offline roots issued (`os/files/image-policy`; [spec 21](../../specs/21-boot-integrity.md) section 8). The owner's script and what it writes: [dev-keys.md](dev-keys.md).

- On `main`, the job `dev sign` writes the index and signs it and both images (`os/tools/dev-publish sign`; only the two digests that the run's dev jobs pushed). `dev read-back` then reads them with the policy and roots inside the images (`verify`); `dev tag` and `variant tag` need both, so no tag moves without a signature that was taken. A run whose tests failed is still signed: a signature says who published an image, and the tags say which one passed.
- The private key is the secret `DEV_SIGN_KEY` (plain PEM) of the environment `dev-image-signing`, which admits runs of `main` only; `dev sign` is the one job that names it. Its certificate is `os/files/image-policy/TEST-dev-sign.crt`, public, issued by an image root, which no firmware holds.
- skopeo cannot attach a certificate to a signature. `sign` lets skopeo write the signatures with a key made for the run, then puts the real key's signature and its certificate in that signature's place.
- The runner's skopeo (1.13) does not know a `pki` policy, so the read-back runs the skopeo inside an image of the runner's architecture. That is why it is a job of its own, with no environment and no right to write. The image is named by digest: this run's own, else (a variant's run alone) the one `rouge-dev:latest` names then, taken only if its signature holds under the policy in the repository; the log says which. After the key's generation is raised, a variant's run alone fails there until `main` has published an image signed with the new key.
- On `main`, the job `signing keys` says in the run's first minute when a secret that signs is missing. No job waits for it.
- On a branch, `dev read-back` is the rehearsal: the run's two images in a registry on the runner, keys made by `os/tools/dev-keys --rehearse`, then refused: the unsigned index, one signed by a key of other roots, and each name's image asked for under the other name. Then the same read-back step as `main`'s. `os/tools/dev-keys-check` checks the keys' policy without a run, at the generation before and after.
- A hardware variant's image has a name of its own (`rouge-apple-dev`, D449; [hardware-variant.md](hardware-variant.md)). It is signed and read back by the same jobs, by the digest that `variant dev` pushed. The image's policy asks each name for its own signature, so a computer refuses another kind's image.
- To replace the key, an image root issues the next generation (`os/tools/dev-keys next`), and one commit puts the new certificate and `gen-N` in the policy. A computer on an older image takes the new key; once it runs the new image it refuses the older ones.

## Versions that may not be skipped (D417)

For whoever publishes a version. A computer that was off for months goes from an old version straight to the newest. Where that cannot work, the version in between is listed in `os/files/update/steps`, and every older computer installs it first, then the newest, by itself.

**When one is needed.** When a new version only works coming from a version at least as new as some published one: a boot piece that the next kernel needs ([hardware-variant.md](hardware-variant.md), "Your promises"), or data that the version before must already be able to read (D415).

**How.**

1. The version in between lands first, on its own, and is published: a green run of `main` gives it its version and the tag `rouge-dev:<version>`.
2. The commit that needs it adds that version to the list, last, with why. Never one commit for both: the version does not exist before its run.

**The rules.**

- A listed version is never just dropped. One that does not start on some computers is replaced by a later one that does, earlier than the next one listed. A version may be inserted. Every version that a listed one lists itself must be listed too: it is installed by its number alone, and the updater refuses one that needs more first. So the replacement has to be a version that does not list the one it replaces, which today means one published before that one was listed.
- None is listed while a supported version does not know the list (one from before T1489 skips it), and `bootc upgrade` typed by hand never reads it.
- Listed versions are kept in the registry for ever, with both images.
- Only the newest version's list counts, never that of a version in between: it names everything an older computer needs.
- A list holds 32 versions at most, and an updater refuses a longer one: raising the limit would leave out the computers furthest behind.
- Sealing stops when a versioned image has no list file, and on a list that is out of order or names a version not older than the image. Before `latest` moves, `os/tools/dev-publish steps` stops on a listed version that is not published for both architectures, or whose label differs from its tag, on an image that has not both architectures, of one version and one variant, and on a list that dropped one that `latest` has with nothing in its place.
- One list for every image. The version in between must be of the computer's own variant and architecture, under the same repository as the name it follows: the updater refuses another, and then installs nothing. **Before a variant is published for the first time,** its repository must carry a version tag for every version on the list, built for that variant; a list entry older than the variant itself must be handled first (a list for each variant is not built).

## A hardware variant alone

A run started by hand with a variant and `variant-only=true` runs the plan and the variant job, nothing else (task T320): `gh workflow run base.yml --ref <branch> -f variant=<name> -f variant-only=true`. The x86_64 image job skips itself on that input; the plan skips every job it decides (`VARIANT=<name> VARIANT_ONLY=true os/tools/ci-plan show <ref> workflow_dispatch` prints it); `dev-seal`, the dev jobs and the tags skip because their images did not run. `variant-only` without a variant stops the plan with an error. The variant job builds the generic owners map it compares with on its own, so it needs no other job. How a variant is built: [hardware-variant.md](hardware-variant.md).

## A crash of our programs in an image test

The integrity tests' desktop machine (G7 and what it records) ends by saying which programs of a person's crashed (task T1888): in G7's evidence, under "programs of a person's that crashed", each with its stack as systemd-coredump made it (module and offset for each frame) and the build id of each of our modules it had mapped, or the file's SHA-256 where it has none (our Rust programs). Each is given with the last lines it wrote, which is where a panic says itself. One of ours that no test asked to crash, which is what makes the row red, is given with the last 200 journal lines of the process and of its unit since it started (a piece of the desktop writes to a pipe that the compositor reads, so its words are among the unit's). Where the main thread has no stack, one line says why: no core was kept, or the core is cut and by whom. The kernel's own lines on the machine's faults follow them: module and offset of a segmentation fault, core or not. The cores of our programs are in the group's artifact, `results/cores/core-<pid>.zst` (`zstd -d`); not the compositor's, which holds the lock's password, nor the secrets service's. A crash of one of ours makes G7 red.

The machine writes its cores to a folder of its disk, not to `/var`, which there is in memory and too small: a core cut short has no stack, or is not kept. To show that the way still works, G7 ends Files with `SIGABRT` last and checks the stack and the core. `os/tests/crash-guest.py` is what reads them.

Node's own stack can be missing, with only the core beside the results, or both can be: what systemd-coredump said is printed after the crashes.

Names and lines for an offset come from the unstripped module of the same build:

- The compositor and Node: the element's artifact holds them under `usr/lib/debug` (the image leaves that domain out). At the commit of the run, `os/tools/bst build ELEMENT`, then `os/tools/bst artifact checkout --deps none --directory DIR ELEMENT` (`rouge/compositor.bst`, `rouge/nodejs.bst`), and compare the build id, or the SHA-256 of the stripped file. The compositor has full debug information (freedesktop-sdk's Rust flags ask for it), Node its symbol names only. GitHub's cache entries hold these artifacts too, but only a workflow can read them.
- The framework's native module (`kit/node-host.bst`): names and lines, `usr/lib/debug` of the same artifact, the same way. GitHub's cache keeps `main`'s artifact only until `main` has built a newer module, so for an older image build the element again at its commit (about 20 minutes).
- freedesktop-sdk's libraries: the same `usr/lib/debug` of their artifacts.

## The size limits of the product images

The lint jobs end with `os/tools/image-size-check` on each product image (T2110): `/usr` unpacked, and the layers as they are published (zstd level 9, added up from the manifest that `os/tools/load-image` writes with `PACKED_MANIFEST`; the archives between jobs hold the layers unpacked). The limits are in `os/files/image-size-limits`, which says who raises one and how. A product image with no line is red. A red line prints the figure, the limit and the ten largest growths by element since main's newest green run (only the elements that have a layer of their own are known by name), and the figures of every run are in its lint report.

## A red run on main: run the failed jobs again

When a run of `main` is red on a test that its change does not touch (a flake), start its failed jobs again ("Re-run failed jobs", or `gh run rerun RUN_ID --failed`), not the whole run: about 25 minutes and a few runners instead of 45 and thirty. The lab and dev tags still move on that run when the second attempt passes, and only then (checked once, task T320):

- GitHub runs again the failed jobs and every job that needs them, so the verdict of the call that failed and the job `dev tag` runs again in the second attempt; the jobs that passed are not run again and keep their result and their outputs (the digest of the job `dev-seal` among them).
- `dev tag` reads the second attempt's results: its `NEEDS` holds the passed jobs' results from the first attempt and the others' from the second, and `os/tools/dev-tag` moves nothing unless all of them are `success`.
- Seen on base run 50711155166 (base/delivery-install, 2026-12-21): the first attempt failed in one integrity group; the second ran that group (its matrix entry built again from the plan job's output, kept from the first attempt), the integrity verdict, which read the call's result as `success`, and the job `lab tag`, since removed (skipped there because a branch has no lab job). Nothing needed changing.
- A second attempt long after the first moves the tags only if no newer commit holds them (the rule never moves them backwards).

## What main takes from a branch's run

A new desktop build moves `kit/node-host.bst` and a kernel change moves `kernel/linux.bst`. Main's cache has no entry for either, though the branch compiled it: a run cannot read another branch's cache, but it can read another run's artifact (the module: task T1491; the kernel: task T2679). `os/tools/from-branch` does both.

- A branch's image job that **compiled** the element uploads it as `module-<KIT_KEY>` or `kernel-<KERNEL_KEY>` (5 days). One that restored it from a cache never does: an earlier commit could have filled that cache.
- The kernel goes with its relink kit, both compiled in that job, or not at all. A partial entry is never handed on.
- A branch's image job restores the module only under its exact key, never an older entry by prefix: it compiles whenever the key moved, so that it has a module to hand on (task T2107: a key moved by `project.conf` alone found the module in an older entry, and `main` compiled it). The kernel is still restored by prefix on a branch.
- On `main`, when the cache has no exact entry, what was uploaded is used only if: the run is this repository's `base.yml`, started by a push or by hand; main holds its commit, and `base.yml`, `os/tools`, `os/plugins` and the element's key inputs are the same there and at the commit main builds (task T2107: a joint branch compiles in an early run and restores later; for the kernel, all of `os/include` counts); the key and the file's checksum match, and the file holds every element; the image job that made it succeeded. Anything else, an API failure included, compiles it. `cache-ARCH.txt` says which (`kit_module=` and `kit_before_build=`, `kernel_handed=` and `kernel_before_build=`).

**What the check shows.** The file was uploaded by a run of this repository's own workflow, at a commit that main holds, with the same workflow, tools and key inputs as main's; it arrived as it was written; BuildStream uses it only under the key it computes itself on main.

**What it does not show.** That the bytes are what the sources compile to. That rests on the branch's run, its runner and what that job had restored from its caches, as main's own compile rests on main's run. The checksum is written by the job that made the file. The line is drawn at what was read and merged: whoever may push a branch here may push main.

The kernel is what gets signed and what Secure Boot measures, so taking it has conditions (decided by lead-coordinator, 2026-12-30): the commit, the workflow, the tools and the inputs match exactly, the reproducibility check compiles it again, and a kernel that a branch's run compiled is never signed with release keys. It is taken only where the workflow says `SIGNING_KEYS: development`; its origin travels with the cache entry and the sealing tools, and `os/tools/seal-image` signs with other than test certificates only a kernel marked `compiled`, which a run of main alone writes (no mark counts as taken). `cache-ARCH.txt` has `kernel_origin=`.

- `base.yml`, a tool, a plugin or a key input changed after the run that compiled it: main compiles.
- So a joint branch that changes a tool after its module or kernel was compiled leaves main to compile: the pin and the tools go in first.
- The reproducibility check compares what was taken up to a day later, after it is published: main saves it to its cache, and the group `rust` (the module) or `kernel` (the kernel and its relink kit) builds it again.
- A difference shows as `kit/node-host.bst: DIFFERENT` or `kernel/linux.bst: DIFFERENT` in that job's `report.txt`.

## The terminal's engine for the desktop: `vt-tag.yml`

The desktop's workflows link the very libghostty-vt that our element builds, without building Zig. They pull `ghcr.io/rougeos/rouge-kit-box:libghostty-vt-PROCESSOR-HASH` (public, no token), where the tag is what `os/tools/libghostty-vt-tag aarch64|x86_64` prints in their checkout (T2734). The image is from scratch and holds the element's files under `/usr`: `include/ghostty`, `lib/<triplet>/libghostty-vt.a` and its pkg-config file, and the licence texts under `share/licenses/rouge/libghostty-vt`. To take them: `id=$(docker create REF); docker cp "$id:/usr" DIR; docker rm "$id"`.

`vt-tag.yml` runs on `main` and `base/**` when an input of the tag changed. A tag that is there ends the job in seconds. A missing one is built in the job, about 35 minutes a processor, and not taken from `base`'s run, whose image jobs take far longer. It is a workflow of its own for that reason, and so that only it may write packages. A tag is never pushed again (looked for again right before the push).

## GitHub's cache: the families

Each image job restores, then saves when needed, these entries (`ARCH` is `x86_64` or `aarch64`; sizes compressed):

| Family | Key | Holds | Saved |
| --- | --- | --- | --- |
| Our elements | `own-ARCH-KERNEL-<hash of os/>`, or that key and `-partial-<run>-<attempt>` (below, "A build that runs out of time") | the artifacts of `os/tools/own-elements`, about 0.5 GB (task T2107; its export prints what each element adds) | when the key missed, also after a build step that failed or ran out of time; a branch keeps one, main the two newest; under the exact name only when every element was copied whole |
| Our large elements | `own-ARCH-blobs-<hash of their BuildStream keys>` (`os/tools/ci-blobs-key`) | the firmware and, on x86_64, Nvidia's user space (`own-elements ... blobs`), 1.1 GB unpacked on x86_64; a branch that changes neither saves none | when the key missed, and both are in the local cache |
| Our kernel | `own-ARCH-kernel-<hash of what builds it>` (of `os/include` only the files it names; no name reads the entries under `aliases:`, which move no build key), or with `-partial-<run>-<attempt>` as above (`kernel.yml` saves in the same family under a name of its own, `KERNEL_YML_KEY` in `os/tools/ci-keys`) | the kernel and its relink kit (`own-elements ... kernel`), about 0.1 GB | when the key missed, also after a build step that failed or ran out of time |
| Node | `own-ARCH-node-<hash of what builds it>` | `rouge/nodejs.bst` ([node.md](node.md)), about 0.04 GB stored (140 to 180 MB on disk) | when the key missed, and Node is in the local cache |
| The framework's native module | `own-ARCH-kit-<hash of what builds it>` | `kit/node-host.bst` (`own-elements ... kit`) | when the key missed, and the module is in the local cache |
| The framework's build tools | `own-ARCH-kitbuild-<hash of what builds them>` | `kit/tools/*.bst` (`own-elements ... kitbuild`), needed only to build | when the key missed, and they are in the local cache |
| A hardware variant's kernel | `own-aarch64-vkernel-NAME-<hash of what builds it>` | the variant's kernel and relink kit (`own-elements ... kernel NAME`) | by the variant job only (`base.yml` run by hand with `variant`), when the key missed |
| freedesktop-sdk's missing artifacts | `fdsdk-ARCH-<pin>-run-<run>-<attempt>` | what the public cache lists but cannot serve, built here; cumulative, about 2.9 GB | when a run built any freedesktop-sdk element, whatever the outcome of the step that built it (not in a cancelled job) |
| Every freedesktop-sdk artifact used | `fdsdk-all-ARCH-<pin>-run-<run>-<attempt>` (the first, plain `fdsdk-all-ARCH-<pin>`) | every other freedesktop-sdk artifact the build used, about 3.75 GB | when nothing was restored; when the entry restored is another pin's and lacked at least `FDSDK_ALL_RESAVE_MIN` (10) of the elements used; and on `main` again when a run pulled that many that its own pin's entry lacked |

`<pin>` is a hash of the freedesktop-sdk junction, the plugin junctions and `project.conf`. Entries named after their run are restored by the `...-run-` prefix, and the plain key is never listed among the restore keys: GitHub prefers an exact match to any prefix, so it returned the first entry ever saved instead of the newest (spec 08 section 4.3; again in base run 50247625306, task T138).

Every save is checked (`os/tools/gh-cache check`): a refused save shows as a "Cache not saved" warning and in the job's `cache-ARCH.txt`. After the saves, each image job prunes the older entries of each family on its own ref (`gh-cache prune`; of our elements a branch keeps one, the older ones deleted as soon as it is there, `gh-cache one`), and on `main` the `cache housekeeping` job deletes the entries of merged and deleted branches and closed pull requests, superseded ones, and freedesktop-sdk entries of a hash that `main` has left, older than three days (`gh-cache sweep`; on a branch it only lists what it would delete). Nothing younger than two hours is deleted, but for a branch's older entries of our elements. Each image job records the cache's size (`gh-cache usage`). The first 10 GB of the repository's cache are free; the limit read 50 GB on 2026-12-27 (below, "The cache's limit").

**The next image on a branch that has landed.** `main`'s housekeeping deletes a merged branch's entries, but keeps those that a run used in the last twelve hours, so that the next image can go on there with a warm cache. Before that rule (2026-12-31) it deleted sixteen entries 90 seconds before image 36 was pushed on the base move's branch: Node, the kernel and freedesktop-sdk's missing artifacts were built again, hours for each architecture. `main`'s own run cannot read a branch's entries, so after a base move it builds everything once in any case.

**A changed slow element: main saves it first, then the branches take main over.** A branch reads main's entries and its own, never another branch's, and main cannot read a branch's. So an element whose recipe or source changed is built again in every branch that takes the change over before main's image jobs have saved it. For most elements that is seconds. For `rouge/bootc.bst`, the kernel, Node and the framework's native module it is the length of the job.

- The case (2026-12-26): a change of licence lines in `bootc.bst` landed, and five branches carried it before main had saved the result. bootc took 27 of the 35 minutes of the build step in one job and 29 of 36 in another; an image job usually takes 13 to 14 minutes in all.
- Before a merge that touches one of these, and before a branch takes main over: `os/tools/bst show --deps none --format '%{full-key}'` of the slow elements on both sides. Where a key differs from what main has saved, wait until main's image jobs have ended. Where all are the same, waiting gains nothing.
- A change of such an element is landed early and by itself, not at the end of a branch with ten other things in it.

**The cache's limit, and the day it fell to 10 GB (2026-12-22, task T538).** The limit reads 100 GB since 2026-12-31, by the owner; 48 GB were in use then, for `main` and one branch of images, under a limit of 50. What is over 10 GB is paid for, about $0.24 a GB and month, so the housekeeping stays as it is. From 16:22 UTC on the day this is about, until then, it read 50 GB, and `FDSDK_ALL_SAVE` is `'true'` again. What follows is what happened and what holds whenever the limit reads 10 GB: read it (`gh api repos/rougeos/rouge/actions/cache/storage-limit`) before blaming a cold build on anything else. That day the repository's cache limit read 10 GB (`gh api repos/rougeos/rouge/actions/cache/storage-limit`); it held 32.7 GB in 35 entries at 12:38 UTC that day (the housekeeping job of run 51059433370), and at 16:08 UTC, after the organization moved under an enterprise account at about 13:25, 10.8 GB in 9 entries: GitHub evicts in order of last read, oldest first, and every x86_64 entry of `main` went. GitHub's documentation: the default is 10 GB a repository; more needs a payment method and a limit set in the cache settings; an enterprise's setting is the most its organizations may set, and an organization's the most its repositories may. Whether joining an enterprise resets an organization's limit is not stated there; the timing says it did. A cold x86_64 image job then ran for more than two hours where a warm one takes 34 minutes (Node alone is about 85 minutes from source). So, whenever the limit is 10 GB:

- `FDSDK_ALL_SAVE` in `base.yml` is set to `'false'`: the `fdsdk-all` entries (4 to 5 GB for each architecture) are not saved. They save only downloads from the public cache: 5.1 minutes for 387 artifacts when measured (T138), so about 10 for the 780 a build uses now; everything else in the table costs far more to lose.
- What must fit: our elements, the kernel, Node, the framework's module and tools, and `fdsdk` (what the public cache cannot serve), for both architectures: about 8.5 GB, which leaves little for anything else. A branch's own copies push `main`'s out, so a merged branch's entries are deleted at once, not at the next housekeeping.
- A workflow that wants cache room says so to the OS coordinator first, as before; the room is counted against the limit.

The `fdsdk-all` decision is printed in every run (step "Decide whether to save freedesktop-sdk's artifacts again", and `fdsdk_all_save=` in `cache-ARCH.txt`): `first`, `resave`, or `none`; on a branch that pulled enough to justify a save, a notice says what a run on `main` would do.

## A build that runs out of time (task T567)

On 2026-12-22 main's x86_64 image job, from an empty cache, built Node for 113 minutes, the framework's module and tools for 19, and had begun its build step 134 minutes after it started (run 51089909796). That step builds the kernel, all our elements and what freedesktop-sdk's cache cannot serve (111 minutes alone when measured, spec 08 section 4.3), and the job's limit, 300 minutes then, would cut it with nothing saved after it. A cut or a late failure now loses minutes, not hours: what the build step had finished is saved.

**The two limits.**

- The image jobs' limit is `minutes` in each one's matrix entry, read by `timeout-minutes`: 360 on x86_64 (the most a hosted runner allows), 300 on aarch64, as before.
- The build step's own is set just before it (step "Give the build step what is left of the job's time"): the job's limit, less the minutes since the job's first step, less 25. So a cold x86_64 job, at 134 minutes when its build starts, gives the build 201; a warm one about 315. The variant job does the same against its 300.
- 25 minutes is about two and a half times what follows a cut build, from the steps' times in earlier runs: stopping it (at most 70 s), exporting and saving what freedesktop-sdk's cache cannot serve (2 to 3 GB: an export of 4 to 5 GB took 1.0 to 3.7 minutes and its save 0.8 to 1.9 in run 50741342183), our elements and the kernel (under a minute), the checks of the saves and the report. The time is counted from the step "Prepare runner", a few seconds after the job's start; the margin covers that too.
- A cold x86_64 job is longer than 360 minutes in all (a build step of 197 minutes with the kernel and freedesktop-sdk's elements cold, run 48952485703, before Node and the framework were added). So it now takes two runs: the first is cut in its build step and saves; the second, or `gh run rerun RUN --failed`, goes on from there.
- Since 2026-12-25 two elements are built at once (T592). A job with nothing in GitHub's cache has not run since; it is estimated at 270 to 375 minutes of building, Node included, where one at a time took 433.
- Why freedesktop-sdk's public cache does not spare that work: it still has the record of nearly every element, but no longer all of the files. In run 51143501673, 20 days after the release we use, 652 elements were asked for and 468 came. For 182 of the other 184 the record was there and the data was not; they are 156 minutes of building, Mesa 23 of them. Our options change none of their keys. So nothing in our project would bring them back: we keep our own copy of them (`fdsdk-…`, above), and a move to a new release soon after it comes out finds the most in the cache.

**What GitHub's documentation says, and what it does not.**

- "Workflow syntax for GitHub Actions", `jobs.<job_id>.timeout-minutes`: "The maximum number of minutes to let a job run before GitHub automatically cancels it. Default: 360", and "If the timeout exceeds the job execution time limit for the runner, the job will be canceled when the execution time limit is met instead." So a job cut by its limit is a cancelled job.
- The same page, `jobs.<job_id>.steps[*].timeout-minutes`: the number of minutes "to run the step before killing the process", "Maximum: 360 for both GitHub-hosted and self-hosted runners". What outcome such a step gets, and whether the steps after it run: **not stated.** The runner's source (`StepsRunner.cs`, actions/runner) marks a step cut by its own limit as failed, with the line `The action '<step>' has timed out after N minutes.`, while the job goes on.
- "Contexts reference": `steps.<step_id>.outcome` is one of "`success`, `failure`, `cancelled`, or `skipped`"; a step's `timeout-minutes` may read `env` and `matrix` (with `github, needs, strategy, job, runner, vars, secrets, steps, inputs`), a job's `matrix` but not `env`. Hence the matrix entry, and an expression for the step's limit.
- "Evaluate expressions in workflows and actions": `cancelled()` "Returns `true` if the workflow was canceled"; `failure()` "Returns `true` when any previous step of a job fails"; and a condition with none of the status functions gets `success()` added. `if: ${{ !cancelled() }}` is the documented way to run after a failure but not in a cancelled run.
- "Workflow cancellation reference": on cancellation the server "re-evaluates `if` conditions for the unfinished steps", and a step whose condition is true goes on (an `always()` step). A step that is stopped gets SIGINT, SIGTERM after 7500 ms, and the runner kills its process tree 2500 ms later; after 5 minutes "the server will forcibly terminate all jobs and steps marked for cancellation that are still running". How long `always()` steps may run after a job's own limit: **not stated.** Seen in branch run 50711493999 (cancelled by a push): its `always()` steps ran.
- "Dependency caching reference": the action searches for `key`, "If there is no hit, it searches for prefix-matches for `key`", then the restore keys, then the default branch; "If there are multiple partial matches for a restore key, the action returns the most recently created cache"; `cache-hit` is "A boolean value to indicate an exact match was found for the key"; and "You cannot change the contents of an existing cache."

**The conditions.** Written to be right whichever outcome a cut step gets, `failure` or `cancelled`, and never in a cancelled job:

| Step | Before | Now |
| --- | --- | --- |
| Stop what the build step left running (new) | | `(steps.build.outcome == 'failure' \|\| steps.build.outcome == 'cancelled') && !cancelled()` |
| Measure the freedesktop-sdk artifacts built here | `always() && steps.build.outcome == 'success'` | `!cancelled()` |
| Save our elements (the export, id `own-export`) | `(success() \|\| steps.build.outcome == 'failure') && ...` | `steps.build.outcome != 'skipped' && !cancelled() && ...` |
| save-own | no status function, so `success()`: it never ran after a failed build, though its export did | `steps.own-export.outcome == 'success' && !cancelled() && ...` |
| save-kernel | `(success() \|\| steps.build.outcome == 'failure') && ...` | `steps.own-export.outcome == 'success' && !cancelled() && ...` |
| save-fdsdk | no status function, so `success()` (and `FDSDK_BUILT`, set only by a measure after a build that succeeded) | `... && !cancelled() && env.FDSDK_BUILT != '' ...` |
| the fdsdk-all decision, export and save | after a build that succeeded | unchanged |

The variant job's export and save of its kernel are changed the same way. A job cut by its own limit, or cancelled by a push, still saves nothing: the saves are minutes of uploads in a window of at most 5 minutes that GitHub does not promise, and the step limit makes a cut job rare.

**Why a step must be stopped after a cut.** BuildStream runs as root, under `sudo`, in a podman container (`os/tools/bst`). The runner's signals go to the step's shell, and a process tree that runs as root may well outlive them. A build still running would take the processors and write to the cache while the export reads it. So after a build step that did not succeed, any container still running is stopped (`podman stop --time 60`: BuildStream ends on SIGTERM, podman kills it after 60 s), with a warning, "Build stopped".

**Why a partial save is safe, entry by entry.** An element that was being built when the build stopped leaves nothing: BuildStream writes an element's ref when its build has ended (a failed build's ref says so), `own-cache export` lists only the elements `bst show` calls `cached`, and `own-cache.py` copies only refs whose `build_success` is set, with the objects they name; an object missing fails the export, and then nothing is saved.

- freedesktop-sdk's missing artifacts (`fdsdk-cache`, `fdsdk-new`). The step "Measure" exports the artifacts this job built (found from the build logs, matched to refs by key) into `fdsdk-new` and copies them into the restored `fdsdk-cache` without overwriting; the whole is saved under a key named after the run. So each entry holds everything the entry it restored held, and more; no run ever matches it exactly; the next run restores the newest by prefix and adds what it builds. A part saved is a step forward, never a stop.
- Our elements (`own-cache`) and the kernel (`own-cache-kernel`). These are saved under exact keys, and a run that hits its exact key saves nothing (`cache-hit`, and an entry cannot be changed). A part saved under the exact key would have every later run with the same `os/` build the rest and never keep it. So after a build that did not succeed, an entry that lacks any element of its list (`own-cache`'s count of the keys it exported against the list's length) is saved as `KEY-partial-<run>-<attempt>`. No run asks for that key exactly. The next run with the same `os/` does not hit, restores the partial entry by prefix (the newest), builds what it lacks and saves the whole under the exact key. An entry that holds its whole list is saved under the exact key, whatever the build's outcome. `gh-cache prune` counts a partial entry among the two newest of its family; `gh-cache sweep` reads its family as `KEY-partial-<run>` and leaves it to the prune and to GitHub's seven days.
- Every freedesktop-sdk artifact used (`fdsdk-all`) stays saved after a build that succeeded only. It saves downloads, about ten minutes, and a part of it would be taken as held: a branch never saves it again.

The products job (`image-products-x86_64`) saves nothing. It now also reads the image job's build step while it waits, and when that job's saves are checked after a build step that failed or ran out of time, it fails instead of building the rest of the image for hours.

**What to read in the first real late failure** (the last item of T567):

- step "Give the build step what is left of the job's time": `build_step_limit_minutes=N`, also in `cache-ARCH.txt`;
- step "Build": `The action 'Build' has timed out after N minutes.` and the step marked failed, not cancelled;
- step "Stop what the build step left running": the warning "Build stopped", or nothing if BuildStream had ended;
- step "Measure": `fdsdk_elements_built=` and the notice that they are saved;
- step "Save our elements": `own_key=` and `kernel_key=`, each the exact key or the key with `-partial-`;
- step "Check the saves": `own_cache_saved=yes`, `kernel_cache_saved=yes`, `fdsdk_cache_saved=yes`;
- the next run's step "Import the cache": `own_cache_hit=` naming the partial entry, then a save under the exact key.

## A test job's time limit

A test job is ended at about three times its longest measured part: accounts 75 minutes (longest part 24), updates 115 (38), integrity 90 (28). The limits were 355, 240 and 180, from when each was one long job.

Why: on 2026-12-22 the containers part of the accounts tests, which takes 7 minutes, ran for 46 on `main` until GitHub lost the runner. It left no log, and with the old limit a runner that stayed up would have held the run for six hours.

When a part grows past a third of its limit, the limit moves with it, in the same commit, with the new measurement here.

Part IG of the updates tests (`rouge-install` into given partitions, task T1876, and the second system of a stick, T1759) takes 22 to 26 minutes for the tests themselves and 30 to 38 in all, by the runner it gets (runs 52082680008, second attempt, and 52088969266). With I17 and I18, the damaged sticks of T2016, it took 32 and 26 in all (runs 52104220443 and 52110680062). It is a part of its own because part IC already takes 18 (run 51834215772).

Part IW (I19, beside a stand-in for Windows, task T1619) is one more, since IG is already the longest. In its first form it took 14 and a half minutes in all (run 52295461744). With two more starts, a third image and one more update it took 20 (run 52377389149), and with the rows for which system starts by itself (T2351) 19, by the runner it gets (run 52381458159).

A job that fails with "the hosted runner lost communication" has no log to read. It is run again once by itself (`gh run rerun RUN --failed`). If the same part is lost a second time, it is a fault of the test (memory or a hang) and gets a task.

## Fetching an image: `os/tools/ci-get-artifact`

Every image and disk that a job of the base workflows takes from a run comes through this tool (task T877). In a step, with the job's token, which needs `actions: read` and nothing more:

```yaml
    - name: Fetch image-x86_64
      env:
        GH_TOKEN: ${{ github.token }}
      run: os/tools/ci-get-artifact image-x86_64 in   # --run ID for another run's
```

It fetches the archive over eight connections, in parts of 64 MiB. A connection that is silent for 30 s, or slower than 2 MB/s over 30 s, is closed, and its part goes on from its last byte over a new one. The archive is checked against the size and the SHA-256 GitHub gives before anything is written to the folder. After 15 minutes in all it gives up with an error. The last line of the step says size, time, speed and how many parts were started again. It unpacks zip archives only, which is what `upload-artifact` makes unless told `archive: false`.

Why: on 2026-12-23 one job of run 51336447614 waited 100 minutes for the 3.5 GB TEST image, until its limit ended it; another took 44 minutes for a 2 GB disk. No test had failed. The ready-made step reads over one connection. By its source it gives up on one that is silent for 30 s, but not on one that trickles, nor on a server that never begins its answer.

The reports, 14 MB at most, stay on the ready-made step, with `timeout-minutes: 10`. A new download does one or the other.

| Fetch, in seconds | Ready-made (runs 51292308476, 51298245085) | The tool (run 51366433931) |
| --- | --- | --- |
| The TEST image, x86_64, 3,512 MB, in the same 19 jobs: median | 146, 127 | 21 |
| the same, shortest to longest | 33 to 376, 36 to 401 | 14 to 41 |
| The TEST image, aarch64, 3,658 MB (lint; dev disk) | 209 and 67, 146 and 231 | 21 and 21 |
| The dev disk, aarch64, 1,993 MB (release file; start) | 16 and 66, 32 and 29 | 11 and 9 |
| All images and disks of the 24 jobs the three runs share, added up | 68 min, 59 min | 10 min |

- Speed: 83 to 251 MB/s for the x86_64 TEST image, unpacking included (6 to 14 s of each fetch).
- Parts started again: none, in 36 fetches of 101 GB. So what the tool does with a connection that stalls or trickles is shown by its self-test only, which the job `plan` runs first in every run.
- Of a whole run: 48 to 58 minutes of runner time. The last test ends about 2 to 3 minutes sooner; that is worked out from the two earlier runs' job times, not seen, since runs differ by more than that.
- Eight connections, measured apart on the x86_64 image (run 51363753618): over 1, 147 s; 4, 38 and 26; 8, 19 and 19; 16, 18 and 18; the ready-made step beside them, 112 and 140.

## The reproducibility check: `repro.yml`

Bit-for-bit identical builds are a goal (D10). Once a day this check builds again what `main` ships and compares the two (task T264).

**What it does.** It takes the commit of `main`'s last green run. Each of our elements, each freedesktop-sdk element that its public cache does not serve, and the three images are built once more from that commit. The new build is compared with `main`'s own: the artifacts in GitHub's cache, and for the images the archives of that run (kept five days). The tool is `os/tools/build-again`.

**What is compared.** Every file's contents and whether it is executable, every link's target, every folder. BuildStream keeps no date, owner or other mode in an artifact, so those can differ only inside an archive, as an image's layers are. When two archives differ, their entries are compared, with date, mode and owner. An image's layers are paired by their place before a file in one is named.

**A verdict belongs to a key.** An element that comes out identical gets a verdict under its BuildStream key, good for 90 days, and is not built again until the key moves. All verdicts are in one small artifact, `build-again-verdicts`, which each run reads from the one before it. If it is lost, everything is built again: a cost, never a wrong answer. An element that differs gets none, so it is built again and red every day until it is mended.

**When.** Every day at 18:17 UTC, on `main`, and by hand before a release: `gh workflow run repro.yml`. Never on a push. That is when the fewest `base` runs are under way: over the seven days from 2026-12-17, each hour from 18:00 to 21:59 UTC saw 1 to 6 of them in all, the busiest hours 45 to 47. So it takes no runner from a landing, and no other workflow waits for it.

### What it costs

Five jobs, each on a hosted runner of its own (`ubuntu-24.04`, 4 processors, 16 GB). Minutes of the whole job, measured on 2026-12-23 and 24 (run 51465304482, where nothing had a verdict yet; run 51489851023 after it, against a green run of `main` nine and a half hours younger):

| Job | Builds again | Everything | The second run | Its files changed, 7 days to 2026-12-23 |
| --- | --- | --- | --- | --- |
| `kernel` | the kernel, its relink kit, Nvidia's modules | 105, on the slowest processor | 1.3, nothing new | in 2 commits |
| `node` | Node | 87 on a fast processor; about 155 on the slowest (worked out) | 1.5, nothing new | in 1 commit |
| `rust` | bootc, the framework's module and its tools | 50 | 28, the module alone | on 6 of the 7 days |
| `fdsdk` | 185 elements of freedesktop-sdk | 156 | 1.4, nothing new | in none: when its pin moves |
| `image` | our other elements, the three images, the planted element | 51, on the slowest processor (53 elements) | 33 (29 of 60 elements) | every day |
| **All, runner time** | | **447** | **65** | |
| **From start to end** | | **156** | **34** | |

- **An ordinary day** takes five machines: three for a minute and a half, two for half an hour to 50 minutes. That is 65 to about 105 minutes of runner time, where one run of `main` takes 440 to 460.
- **A day after the kernel moved** adds about 105 minutes, after Node 90 to 155, after freedesktop-sdk's pin everything: 447 and more.
- Of a job that builds, 7 to 13 minutes go into fetching and unpacking `main`'s caches, not into building.
- The limits are about twice the slowest time: 200, 300, 140, 330 and 140 minutes.

### When a job is red

1. **Which element and which file.** The run's page shows one error line for each element: its name and its first differing file. All of them are in the job's summary, and in `report.txt` of the artifact `build-again-GROUP` (14 days): `gh run download RUN -n build-again-GROUP`.
2. **What differs.** The same artifact holds both copies of the first 25 files under 200 MB, in `differing/main/ELEMENT/PATH` and `differing/again/ELEMENT/PATH`. `diff` or `diffoscope` on the two says what it is. Usual causes: a date, a random name, the machine (its memory, its processors), the order of a folder's files.
3. **`DIFFERENT` or `NOT COMPARED`.** The second is not a difference: something was missing, and the line says what. Usually `main`'s entry has left GitHub's cache, or its images are past their five days. The next green run of `main` brings them back. Two cases of freedesktop-sdk's elements are settled without that: one that `main` itself took from freedesktop-sdk's cache is not ours to compare, and one whose copy in `main`'s entry lacks a part is built two times.
4. **Build that one element two times by hand**, to see the difference again or to try a repair:

   ```sh
   # On a hosted runner, from a branch or main; several names are possible.
   gh workflow run repro.yml --ref base/<name> -f twice=kit/node-host.bst

   # Or on a Linux machine with podman, as root. BST_CACHE is a folder on a local disk.
   sudo BST_CACHE=/var/cache/bst os/tools/build-again twice out x86_64 kit/node-host.bst
   ```

   Both end with the same report; on your own machine the copies are in `out/differing`. An artifact that the cache already holds stands for the first build. On an arm64 machine, `aarch64` takes the place of `x86_64`; in a build machine on the owner's Mac, through the shared lock (`build/locks/heavy`).
5. **Tell the OS coordinator**, with the element, the file and the cause. The repair moves the element's key, so the next daily run gives the verdict.

When several differ, begin with the one that the others are built from: its difference may be theirs.

### Every element is in a group

`os/tools/own-elements check`, in `base.yml`'s lint job, refuses an element that is in no group, or not named there as left out, with the reason. Left out today: a hardware variant's elements, what is in no image, and what an image is composed from (its files are compared in the image).

That the check can still find a difference is shown in every run: the image job builds `test/build-again-plant.bst` two times, which differs on purpose, and fails unless every difference is named.

### What it does not prove

- **Nobody builds the whole chain from nothing any more.** Until 2026-12-23 two runners each built everything of ours from an empty cache. Now each element is built from what `main` made before it. If every element is green, a build from nothing gives the same image; that is reasoned, not seen.
- The 460 or so freedesktop-sdk elements that its public cache serves are taken as they are.
- Only x86_64 is checked every day. By hand, `-f arch=aarch64` builds the same groups; it has not been tried.
- An element is built once more, not many times: a fault that shows once in many builds is found only by luck.
- The sealing is no longer compared here: `integrity.yml` seals one image twice in every run and compares.

**Why it was changed.** A job may have six hours, and the old check built everything in one: 301 minutes on a fast processor on 2026-12-19, about 490 on the slowest (worked out). Its last run on `main` (51354768752) ended one of its two builds after 291 minutes and lost the other at its limit of 330. The two differ because of the processor a job happens to get: the same element takes 1.25 to 2.26 times as long on an EPYC 7763 as on an EPYC 9V45.

## Fetch failures

The build runs through `os/tools/bst-fetch-retry`: when BuildStream's summary shows a failed fetch and no failed build, the build is run again, up to three attempts in all, 20 seconds apart. BuildStream's own `network-retries` (four, in `os/tools/buildstream.conf`) retry a download in the same second and do not retry a fetch that ends in a plugin error; run 50210484107 failed so on one crate.

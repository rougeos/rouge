---
id: T259
title: Weekly performance review, OS: week of 2026-12-24
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T10:07Z
---

## Goal

The weekly review of where the time and the resources go (AGENTS.md, coordinator responsibilities), due by 2026-12-24, build system and product. Measurements already in hand to start from:

(1) Node built alone, cold, on hosted runners on 2026-12-19:
- arm64 59 min in one run and 89 min in another started 52 minutes later (runs 50464526129 and 50469217725);
- x86_64 over 110 min in the first and about 92 in the second, against 81 on its branch: a spread of 50 percent for the same sources, to explain from the step logs (runner model, cores, whether two cold builds shared a host) and to shorten (jobs, LTO, what of Node we do not need).

(2) With Node restored, main's image jobs took 19 min (x86_64) and 25 min (arm64) in run 50475130589.

(3) The variant kernel, cold: 84 min.

(4) A branch's cache entry cannot be read by main, so each merge of an element with its own entry costs one cold build on main, and every branch that merges main before it is saved pays it too: say what would avoid it (building the entry on main by dispatch before the merge is one way).

(5) Kit's native module, 9 to 14.5 min on arm64, x86_64 unmeasured.

(6) Old published versions in the registry to clean.

(7) The accounts O job grew by about 2 min with the services tests

## Done when

- [x] A ranked list of cuts with a measurement for each, for the build system and for the product
- [x] The ones worth doing are tasks on the board

## Log

- 2026-12-19T11:16Z Coordinator, a correction to measurement (3):
  - the variant job on main does not restore Node's cache entry (the variants pattern and Node merged the same morning, and the variant job was written before Node's step existed), so the 84 min of main's variant run 50464075195 were the variant kernel AND Node compiled cold, not the kernel alone.
  - Found by the T243 agent on its branch (its variant job was still building after 55 min) and fixed there; the fix reaches main with stage 1b.
  - Also from the desktop coordinator: hosted runners about a quarter slower since about 09:15 UTC on unchanged code (its control job: median 1.455 against 1.145 that morning), which fits Node's 59 against 89 min on arm64
- 2026-12-19T12:03Z Coordinator, from the desktop coordinator's measurement of the framework's native module as an element (run 50482640830, cold, standard runners, on a slow-runner morning): arm64 build 14 min 55 s, peak rustc 7.0 GiB;
  - x86_64 14 min 48 s, 6.9 GiB; lowest available memory 6.3 and 6.5 of 15.9 GiB.
  - So no larger runner is needed
- 2026-12-19T12:11Z Coordinator, a bottleneck that is not the build system:
  - on 2026-12-19 two agents sat silent, one for 105 minutes waiting for the notification of a run that had failed in its first 8 minutes, one for about 45 minutes inside a VM trial, while the messages sent to them waited for a tool round that did not come.
  - The coordinator's watch on task logs found both (at 75 then 60 minutes), but the first was only noticed through a neighbour's alarm.
  - What would lift it: briefs that forbid ending a turn on a run's notification (wait with a command that returns), a time limit on every command that talks to a VM, and the watch at 45 minutes for a task with a run in flight
- 2026-12-19T13:24Z Coordinator: a limit of the product found by a red run, for the review: free space for an update.
  - Reserve min(4 GiB, partition/8) against bootc's requirement of the whole compressed image (2.0 GB today); 2.06 GB free measured on a 16 GiB disk with one person signed in. T262
- 2026-12-19T13:43Z Coordinator: for the review: test PE (product sysext/confext) failed once on a branch that does not touch it (run 50486205808, 'rouge-it-sx-uki: its marker written when let in by hand: False') and passed on main before and after (50490206019).
  - One occurrence: a flake to count, not yet to chase
- 2026-12-19T13:45Z Coordinator: second stall of the T213 agent today (68 minutes, 12:36 to 13:45 UTC; the first was 105).
  - Both times it had ended a step waiting on something that did not come, and a message sent to it was not read until it was stopped and resumed.
  - The stall watch (agents' own entries, 45 minutes) caught it at 46 minutes; my first response, a message, cost 22 more.
  - Rule for myself: at the watch's first alarm, look at the worktree's file times, and if nothing moved, stop and resume at once
- 2026-12-21T01:44Z Coordinator: the PE flake is seen a second time (run 50703227256, stage 3 of T260; first on base/delivery-install on 2026-12-19): about one run in seven goes red on a control step of the test, each costing a rerun of 40 to 60 minutes and, on main, a lab tag that does not move.
  - Now its own task, queued for the first free agent
- 2026-12-21T03:09Z Coordinator: a second cause of random red runs found (run 50711155166, U3): tests that restart a guest re-quiet its shell without clearing the prompt command (os/tests/integrity.py, four places), so a status line is sometimes polluted and the test fails.
  - Fixed at the next merge. The PE failure (T269) is not this one: that test reads through SSH, not the console
- 2026-12-21T03:33Z Coordinator: a bottleneck seen on the desktop's branch base/kit-build-tools (run 50711493999): its image jobs sat over an hour in the Build step where main takes 6 to 7 minutes.
  - Cause, from os/tools/ci-keys run on both trees:
  - the branch adds four lines to os/include/aliases.yml and two to os/project.conf, and every cache name hashes those files, so the kernel, Node, the module and the freedesktop-sdk entries are all missed by name and the kernel is compiled again (about an hour on each architecture).
  - The same hour is paid once on main at the merge.
  - To do in this review: name the kernel's entry from the kernel's own inputs (its element, its config, the sources it uses), so that an unrelated alias does not move it; the same question for Node
- 2026-12-21T03:46Z Coordinator: main's run 50715503741 (after the no-TPM merge) failed on one check of the accounts stress test, and the fault was the test's: after a power cut at a random moment that did not count as landed, it expected the new password to open, taking 'not landed' for 'the change had finished'.
  - In this run the freeze of the service had failed (noted by the test itself as info-freeze-failed), the change was still under way, and the old password opened, which is a correct outcome.
  - Fixed: the new password is required only when the guest saw the change answered done before the cut; check written first and seen to fail (os/tests/test_harness.py).
  - Third cause of a random red run found this week, after the console's prompt sequence (U3) and the extension test (T269, open)
- 2026-12-21T04:24Z Coordinator: a measured bottleneck for this review, from the cancelled run 50711493999 (the desktop's branch base/kit-build-tools, arm64 image job, log read whole). The branch adds two source aliases and one source plugin to the two project-wide files; the name of the cache entry that holds the freedesktop-sdk artifacts its public cache does not serve (fdsdk-<arch>-<hash>) takes those files in, and its restore step has no fallback to another hash, unlike fdsdk-all's
  - cost: 174 freedesktop-sdk elements compiled from source, 02:27 to 04:19Z, about 112 minutes (mesa 14m46, glycin 10m27, systemd-base 5m57, gstreamer-plugins-rs 5m40); main's entry of 1972 MiB held them
  - my first reading (the kernel compiled again, about an hour) was wrong: the kernel restored by prefix. From that wrong number I gave the desktop's coordinator a time after which to cancel; it cancelled at 04:21Z, with the job on its last element, one to three minutes from the end of Build, and a cancelled run saves nothing
  - fix now: a fallback restore-key fdsdk-<arch>- on that step, pushed to main with the install command's merge
  - to do in this review: bound that entry (with a fallback it carries old versions' artifacts along for ever: keep only keys the build lists); narrow the other names the same way; and find a way to read a Build step's progress while it runs (the desktop's coordinator cancelled blind because a running job's log cannot be read through the API)
- 2026-12-21T04:31Z Coordinator: for the product part of this review (image size), found by the desktop's coordinator in the booted TEST image from main: the product and TEST images carry freedesktop-sdk's components/dictionaries.bst (hunspell, hyphen, mythes): 63 language folders, 327 dictionaries, about 280 MB under /usr/share/locale/<lang>/hunspell
  - to find out: which element of ours pulls it in, and what reads it today (the desktop's spell checker will; its coordinator says which dictionaries and from which path)
  - which languages the product carries is a product choice: put to the owner from this review with the sizes per language, not before
  - the notices are mixed per language (GPL, LGPL, MPL, BSD, MIT, Apache, CC-BY-SA, LPPL, public domain); no notice folder was found for Odia (checked by a keyword search per folder, not per file): a gap to confirm, in freedesktop-sdk's element, not ours
  - not a D122 question: D122 is about the files of our repository
- 2026-12-21T05:02Z Coordinator: for the dictionaries (image size):
  - the desktop's spell checker reads /usr/share/hunspell (links into /usr/share/locale/<lang>/hunspell/), one dictionary per language of the session's locale, plus en_US when none is English;
  - today it opens en_US only.
  - So whatever is cut keeps /usr/share/hunspell, its links and en_US at least
- 2026-12-21T05:15Z Coordinator: the fallback restore-key (00511e19) is seen working: on the desktop's branch, run 50729951239, the aarch64 image job passed 33 minutes after the push with the branch's own module rebuilt cold, against 112 minutes of freedesktop-sdk compiles in the run before it. Left for this review: bound the entry's growth, narrow the other names, and a way to read a running Build step
- 2026-12-21T05:49Z Coordinator: a fourth cause of red runs that is not our code, found on the desktop's branch run 50729951239: a test job died in 15 s, before any test, because apt-get update exits 100 when packages.microsoft.com (a source the runner image lists, and from which we install nothing) answers 403
  - fixed: os/tools/ci-apt-update sets aside every package source that is not Ubuntu's and tries three times; used by the OS workflows and ci-prepare; tried in an Ubuntu 24.04 container with a broken extra source
  - the desktop's and the framework's workflows have the same line (desktop.yml, kit.yml): told their coordinator
  - main is serial: one merge, one run of about 40 minutes, and six branches are heading for it. Branches each green on their own are landed together in one push from now on, and split only if that run fails
- 2026-12-21T06:43Z Coordinator: a wait of my own making, found by reading the workflow when another coordinator announced a push: on main, runs have not cancelled or waited for one another since 2026-12-17 (each commit has its own run), but I was still holding merges until main's run in progress ended. Today the services merge, ready at 05:38Z, was pushed at 06:15Z: 37 minutes for nothing. AGENTS.md's note on concurrency now says main is the exception; a ready merge goes to main at once. main is therefore not serial, and what I told the owner about a queue of three hours was wrong: the limit is each branch's own run, not main's
- 2026-12-21T08:15Z Coordinator: a stall of 110 minutes on T277 (2026-12-21, 06:26Z to 08:16Z): the agent sat on one command that never returned. My message at 80 minutes could not wake it, because a message is delivered at the agent's next tool round. Since then: at the limit I read the agent's transcript's last entry and whether its command still runs, and stop and resume it if not; the watch's limit goes back to 70 minutes
- 2026-12-21T08:29Z Coordinator: the package-list tool was called by a relative path from the desktop workflow's job, whose default working folder is the compositor's: exit 127 in 0 s, and the desktop workflow red on main from 06:16Z to 08:30Z (two runs), found and fixed by the desktop's coordinator. No other workflow calls it from a job with a default working folder (checked, all eight). The tool's header now says how it is called. Nobody was reading the desktop workflow's result on main in those two hours: a red run of a quick workflow on main should wake its coordinator
- 2026-12-21T08:50Z Coordinator: a fifth cause of random red runs on main, 2026-12-21: the services test SV11's masked case, a journal line read from a window by the clock that did not hold it (run 50756343822; it had passed four runs). T311. Cost: the lab tag held for one run, about 45 minutes of delay for the lab check of T301
- 2026-12-21T09:09Z Coordinator: for the next organization review of the OS part: the lint job's 'Lint and measure' step in base.yml is at GitHub's limit for one run block (21,000 characters; a push that took it to 21,207 was refused before any job started, 2026-12-21, the desktop's image agent). A step that long is a script that lives in a workflow: it should be a tool under os/tools with a self-test, like the others. Same question for any other step over a few thousand characters
- 2026-12-21T09:27Z Coordinator: a sixth cause of random red runs, and it was my own limit again: D3's 2 s for a start of the machine area that makes nothing, which a loaded runner took 2.02 and 2.12 s to do (run 50761201774, on a branch that does not touch it). The limits now sit under the waits they rule out (4 s under the 5 s wait, 8 s under the 10 s one) instead of near what a quiet runner measured. Rule I take from the two D3 failures: a limit that proves the absence of a known wait is set from that wait, not from a measurement of a good run
- 2026-12-21T09:47Z started
- 2026-12-21T10:00Z Agent (review): the critical path of base.yml on main, measured on the last 10 finished runs (8 on 2026-12-21, 2 on 2026-12-19).
  - image x86_64 (14.4 to 41.8 min) then the slowest x86_64 test job (accounts O, 21.5 to 27.9 min) then verdict and lab tag; aarch64 is never on it.
  - Queueing is not a limit: jobs waited 2 to 6 s for a runner, 135 s at most (one verdict job).
  - In the x86_64 image job, the Build step is the three images composed one after another (run 50759663884: oci/image 2:29, oci/test/image 2:58, oci/nvidia/image 2:39, their filesystems 0:33 to 0:35 each); every test but the product, memory and lint jobs needs only the TEST image.
  - 3 of the 10 runs were red, all on tests or the registry, none on the change: accounts short-1, integrity memory plus a GHCR upload 500 (lab publish, retry added since), accounts O (SV11).
- 2026-12-21T10:00Z Agent (review): waits that are always reached, in the tamper tests (run 50759663884, from the job logs' timestamps).
  - tamper_boot() waits the whole wait_s for a login that must not come: T1a 243 s, T1b 241 s, T4a/b/c 121 s each in tamper-1 (14.1 of its 16.0 min of tests); T3 242 s, T7b, T5, T6 121 to 122 s each in tamper-2 (10.1 of 12.7 min).
  - A normal start reaches its login in 16 to 17 s (S1), so the wait could end on the expected evidence (the second kernel start after rd.emergency=reboot, or the firmware's refusal) with a short margin.
  - Accounts O, the longest job: part O 488 s, part FP 419 s (one step of F2 installing the small test runtime and app took 245.1 s), F4 83 s, SV 185 s.
- 2026-12-21T10:00Z Agent (review): cache names, measured over main's 39 commits since 2026-12-14 that touched elements, includes, project.conf or plugins.
  - The kernel's entry name moved 13 times; its own inputs (os/elements/kernel, os/files/kernel, the junction) 4 times. Node's name 6 times against 2, the module's 8.
  - In the 10 runs, no kernel or Node compile came from it (the prefix fallback restored), so the cost today is a re-export and re-save of seconds each, not an hour.
  - The freedesktop-sdk name moved at 1675c116 only because a source kind (go_module) was declared under the community plugins' junction, which ci-keys' cut does not cover: run 50741342183 exported and saved both fdsdk-all entries again (5.6 min on aarch64, 1.8 on x86_64) and the cache now holds both versions (9.1 and 9.0 GB).
- 2026-12-21T10:00Z Agent (review): GitHub's cache at 09:50Z: 43.5 GB in 40 entries, of a 50 GB limit; 10 GB free, the rest paid.
  - fdsdk-all of the old key d80a511: 8.96 GB, still read by branches; main holds 5 own-cache pairs (1.86 GB each) because the prune keeps anything under two hours old.
  - main's saves are being made (own_cache_saved=yes on both architectures, run 50759663884); no refused save seen.
- 2026-12-21T10:01Z Agent (review): rebuilt every run although unchanged: services/example/example.bst (36 s x86_64, 21 s aarch64) and test/machine-secret-none.bst.
  - They are in no list of os/tools/own-elements, so no cache entry holds them (cache coverage of run 50759663884: must_build=8, these two among them, the rest the images and their layers).
  - Every service another team adds under os/elements/services/ would join them; a glob of that folder in the list closes it.
- 2026-12-21T10:01Z Agent (review): what every x86_64 test job pays before its tests (run 50759663884): download 0.6 to 5.4 min, load 0.9 to 2.5, unpack the sealing tools about 1.3 to 1.7, seal 1.5 to 6.8, install 0.8 to 3.5; 5 to 12 min a job, about 16 jobs.
  - The artifact image-x86_64 is 3.3 GiB and more than half of it is the sealing tools (seal-tools-x86_64.tar.zst, 1.89 GB, against 1.62 GB for the TEST image itself): about 30 GB of the 53 GB downloaded per run.
- 2026-12-21T10:01Z Agent (review): image size, from the sealed product image's composefs dump (x86_64, run 50759663884; 3,433 MB unique, 1.31 GB compressed).
  - Dictionaries (hunspell, mythes, hyphen): 460 MB for 64 languages; en_US is 22 MB of it.
  - Mesa's OpenCL stack, which nothing on the desktop path uses: Rusticl 45.5, libclang-cpp 72.2, libclc about 64, SPIRV 5.3, clang headers 8.3 MB.
  - Firmware 551 MB, of which Nvidia GSP in two versions (535.113.01 42.1 MB beside 570.144 69.9 MB); glibc locales 233 MB (500); translations 179 MB; foomatic-db 96 MB in 13,299 files; podman-remote 39.8 MB; ghostscript's PCL and XPS interpreters 49.5 MB; xgettext 13.8 MB; bootc-integration-tests 5.6 MB.
  - aarch64 is 1.61 GB compressed against 1.31: Qualcomm firmware 283 MB, and 60.8 MB of Qualcomm ADSP firmware stored in every aarch64 UKI's initramfs (87.6 MB stored, against 24.3 MB on x86_64).
- 2026-12-21T10:01Z Agent (review): from the lab file (published dev image, second start): firmware 9.57 s of the 15.81 s; userspace 3.79 s; the critical chain is dbus.service (+1.156 s) then the dev image's rouge-dev-user (+1.360 s, TEST/dev only); udisks2 starts at boot for 1.26 s.
  - The root showed 4.1 GiB available of 953 GB with the dev account signed in: the T262 limit, seen on real hardware.
  - Memory: 1,138 MiB used; the largest cgroups are the dev session (360 MiB), systemd-udevd (133 MiB) and PID 1 (120 MiB), but these counts include page cache, so they do not yet say what is resident.
- 2026-12-21T10:05Z Agent (review): finished; the ranked lists and the lab measurements still needed are in my report to the coordinator.
  - First three, build: wait for a heavy cache entry that a running main run is compiling (at least six redundant compiles this week, 15 to 120 min each); compose the product and Nvidia images in a job of their own (about 6 to 8 min off every run); end the tamper waits on evidence and move part F out of accounts O (the two longest test jobs).
  - Product: T262 first (4.1 GiB free on the lab with dev signed in), then the dictionaries (460 MB, 64 languages) as the owner's choice.
  - Not done by me: marking done, and the tasks for the cuts.
- 2026-12-21T10:07Z Coordinator: the review read (the agent's report, 13 cuts for the build system and 9 for the product, each with its run, job and step; about 75 API calls, no VM, nothing changed), and what I ran on the lab machine for what it could not measure
  - one claim corrected: with dev signed in and 4.1 GiB free the lab machine DID update today (the image is 1.9 GiB compressed); the refusal comes when the compressed image nears the 4 GiB reserve, as T262 says
  - the first start after an install (10.9 s of userspace against 3.8 s): 6.3 s is the dev image making its test account (key derivation and its folder), 0.9 s making the machine area; first start only, and the account's part is the dev image's
  - the system bus starts in 18 ms; its place on the critical chain is where it waits, not a cost
  - resident memory at idle with our session: 1.2 GB used of 31.8; the largest process is the background piece's Node, 360 MB resident (the session's slice holds 163 MB of anonymous memory in all), then our compositor at 98 MB; told to the desktop's coordinator, whose review it belongs to
  - tasks made, all queued: T319 (a heavy element compiled once), T320 (ten minutes off every run: the image job split, the tamper tests' waits, accounts O), T321 (cache names from their own inputs), T322 (image size, with three choices for the owner not yet asked)
  - left in the report, not made tasks: the sealing tools artifact (1.89 GB, in every test job), the Release upload as a draft, sealing the TEST disk once a run (needs the run's TEST key as an artifact: the owner's call), a Build step per target
  - my rule from today, at no cost: a merge that brings a cold heavy element is pushed alone, and nothing else is merged until its cache entry is saved
  - not measured by anyone yet: sleep and wake, sign-in time on hardware, shutdown, frame times
- 2026-12-21T10:07Z checked: A ranked list of cuts with a measurement for each, for the build system and for the product
- 2026-12-21T10:07Z checked: The ones worth doing are tasks on the board
- 2026-12-21T10:07Z done

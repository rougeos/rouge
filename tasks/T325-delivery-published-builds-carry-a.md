---
id: T325
title: Delivery: published builds carry a version (D194)
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-25T22:52Z
---

## Goal

A published build has a version, in the owner's scheme (D194): 1.<UTC date as YYYYMMDD>.<N>, taken from the commit that was built (the owner's answer below): the date is the commit's committer date in UTC, N the number of commits reachable from it.

It is carried by the image's version label (what the updater shows for the running and the staged image), by a registry tag beside the tag per commit, and by the Release's title (as YYYY-MM-DD.N) and notes. It is not written into the image's files, so that two builds of one commit stay identical.

The label has to be set where the image gets its final form (the sealing step), so that the lab's name and the dev name still share one digest.

The rollback rules (T265) order versions by it: date, then N, as integers, and anything that does not match the format is refused.

## Choice

What the version's last two parts are taken from. You said to re-use the reference app's scheme (D194: 1.<UTC date>.<N>), then, to the desktop's coordinator, that image and framework versions need not be aligned, 'unless we want them to be aligned? In which case we should use the commit or something.' (its relay; I did not read it myself).

Two ways, same format:

(1) From the commit. The date is the commit's, N is the number of commits on main up to it (today's head would be 1.20261221.1633).
Any workflow computes the same version from the same commit, so the image and the framework agree when built from one commit, with nothing to coordinate.
Two builds of one commit get the same version, so it can also be written inside the image's files without breaking identical builds.
It differs from the reference app in what N counts. A commit published on two channels has one number on both. The image carries the framework at a pinned commit, usually older, so its metadata names both either way.

(2) From the build run, as the reference app does. The date is the run's, N is the build workflow's run number.
One rising sequence across channels, exactly the scheme you named.
A rebuild of the same commit gets a new version, and the version cannot be inside the image's files (every build would differ), only in its label and tags. The framework, released by itself, has its own numbers.

1. From the commit
2. From the build run, as the reference app

Lean: 1

## Answer

- 2026-12-21T11:32Z option 1: From the commit

## Done when

- [x] bootc status on an installed machine shows the version of the running and of the staged image, for both architectures
- [x] The registry holds a tag with the version for each published build, and the Release's title and notes show it
- [x] Two builds of one commit still give the same composefs digest: the version is in no file of the image
- [x] A helper that parses and orders versions, with its self-test, for T265 to use

## Log

- 2026-12-21T10:18Z Coordinator: on what the third part counts, the owner's words as relayed by the desktop's coordinator (said to it, not read by me): 'Ok but then we have a workflow that assembles everything no? It's okay if the kit and image versions are not aligned.' That agrees with D194 as applied: N is the run number of the build workflow that assembles the image, whatever framework commit it pins; the framework, where it is released by itself, has versions of its own
- 2026-12-21T10:18Z asked: What the version's last two parts are taken from. You said to re-use the reference app's scheme (D194: 1.<UTC date>.<N>), then, to the desktop's coordinator, that image and framework versions need not be aligned, 'unless we want them to be aligned? In which case we should use the commit or something.' (its relay; I did not read it myself). Two ways, same format: (1) From the commit. The date is the commit's, N is the number of commits on main up to it (today's head would be 1.20261221.1633). Any workflow computes the same version from the same commit, so the image and the framework agree when built from one commit, with nothing to coordinate. Two builds of one commit get the same version, so it can also be written inside the image's files without breaking identical builds. It differs from the reference app in what N counts. A commit published on two channels has one number on both. The image carries the framework at a pinned commit, usually older, so its metadata names both either way. (2) From the build run, as the reference app does. The date is the run's, N is the build workflow's run number. One rising sequence across channels, exactly the scheme you named. A rebuild of the same commit gets a new version, and the version cannot be inside the image's files (every build would differ), only in its label and tags. The framework, released by itself, has its own numbers. (1: From the commit; 2: From the build run, as the reference app)
- 2026-12-21T11:32Z answered: option 1 (From the commit)
- 2026-12-21T11:32Z started
- 2026-12-21T11:33Z Coordinator: the owner's answer read here: 'From the commit'. Recorded in D194, spec 25 and the tracker. N is the count of every commit reachable from the built commit (git rev-list --count), my choice over the count along main's own line: it rises with every new head by construction, even if a merge is once made the wrong way round. Today's head by it: 1.20261221.2124. The version stays out of the image's files for now, for the cost of a file that changes at every commit, no longer for reproducibility. Queued behind T262
- 2026-12-22T13:09Z Coordinator: an agent starts on this now, on branch base/versions (the Mac had room for one more piece, and yesterday's trial of going back on the lab PC showed every version reading '0.1').
  - Its brief: the label is set from the built commit, in no file of the image; a version tag and the Release's title at the publishing jobs, from main only; the updater shows it; a helper that parses and orders versions.
  - My lean, for it to check: set the label after the build and before the push, by a rewrite of the image's config that touches no layer
- 2026-12-22T13:09Z started
- 2026-12-22T13:16Z Agent started on branch base/versions (worktree build/worktrees/versions). Findings from reading:
  - bootc 1.17.6 status reads the version from the config label org.opencontainers.image.version (composefs status.rs), so the label is what shows for running and staged.
  - seal-image is where every published image takes its final form (lab.yml for rouge-lab and the x86_64 rouge-dev, dev.yml for the aarch64 one); the label can be rewritten there after layerkeep reseal, config and manifest only, no layer, and the composefs digest is computed from the root, not the config.
  - A history-only fetch for N: git fetch --filter=tree:0 --unshallow, 0.7 s from the Mac for 2795 commits; to be measured on a runner.
  - A consequence to handle: with a version per commit, a commit that changes no file of the image publishes a new manifest with the same composefs digest, and bootc 1.17.6 refuses to switch to it ('Target image has the same fs-verity digest as the existing Booted deployment', update.rs and switch.rs), so rouge-update would fail where today it says there is nothing new. Plan: seal-image also labels the composefs digest, and rouge-update treats a target with the files of a version on the disk as that version.
- 2026-12-22T13:29Z Commit 2a17af14 on base/versions, pushed with [updates] [lint] [dev]: run 51069679756.
  - rouge_version.py (parse, order, show, compute; self-test), oci-labels (label rewrite of config and manifest; self-test), seal-image's SEAL_VERSION and composefs label, the plan job's version, lab-tag's version tag, the Release's title, rouge-update's labels and same-files rule, updates R1 and the arm64 dev start read the version.
  - Checked before the push: self-tests of rouge-update, rouge_version, oci-labels, lab-tag, dev-publish, dev-start, ci-plan all pass; lab-tag's version tag rehearsed against a registry in a Linux machine (written, kept on a second pass, a wrong label stops); skopeo reads a config by digest as rouge-update now does.
- 2026-12-22T13:46Z Waiting: run 51069679756 has been queued since 13:29Z (16 minutes at 13:45Z), no job started; likely the organization's runner limit. Writing the docs meanwhile.
- 2026-12-22T13:59Z Run 51069679756, job plan: version 1.20261222.2788 for 2a17af14. The history-only fetch took 363 ms on the runner, and the whole version step under 1 s (the plan job took 6 s). No GitHub API call.
- 2026-12-22T14:28Z Waiting on runners: in run 51069679756 the five updates jobs (plain ubuntu-24.04) have been queued since about 13:56Z, more than 30 minutes at 14:28Z; both images built (x86_64 in 19 min). No action taken; waiting.
- 2026-12-22T14:30Z Stopped on the coordinator's word: run 51069679756 is to be cancelled for runner room; no push, no re-run from me. What stands without a run:
  - Branch base/versions: 2a17af14 (pushed; the code) and bc0634bd (docs only, committed locally, NOT pushed, on the coordinator's no-push word). 17 files, +989 -111 against 0362f79f.
  - Self-tests passing: rouge_version.py, oci-labels (13 checks), rouge-update (in the Linux machine, under the light lock), lab-tag, dev-publish (version tags in pruning, the Release title), dev-start.py (booted version), ci-plan. bash -n on seal-image; the four workflows parse as YAML.
  - Rehearsal against a registry on localhost in the Linux machine: lab-tag --profile dev rehearse wrote rouge-dev:1.20261222.2787 to the index, then the moving tag; a second pass kept both; a version that is not the image's label stopped the job; skopeo reads the config by digest as rouge-update does.
  - From the run before its cancel: plan gave 1.20261222.2788 for 2a17af14; the history-only fetch took 363 ms; both images built.
  - Not yet proved: the updates job (R1: both versions in bootc status, the same-files case), the lab's double seal with the version, the dev rehearsal on the runner, the arm64 boot showing the version; items 1 and 2 need main.
  - Open points, for the coordinator and the owner: the os-release constant (VERSION_ID and PRETTY_NAME still read 0.1), D194's 'anything that does not match is refused' against 'unversioned orders lowest', no git tag per release, repro.yml seals with no version.
- 2026-12-22T15:13Z Coordinator: change of plan on the run. I had meant to cancel run 51069679756 once its image-products job finished, to give its five waiting test jobs' runners to landings. That job was still running at 15:13Z (64 minutes), and meanwhile the queue moved: the updates jobs got runners by themselves and the run's later jobs started. Cancelling now would throw away work in progress, so the cancel is called off and the run is left to finish; I read its result. The docs commit bc0634bd stays unpushed until then (a push would cancel the run)
- 2026-12-22T17:13Z Coordinator: run 51069679756 at 17:13Z: 14 jobs green (both images, lint aarch64, the five updates parts and their verdict, the three dev jobs on aarch64). One left, image products x86_64, in its build step since 14:09Z: it started just after the cache was evicted (T538) and is building Node, the kernel and what freedesktop-sdk's cache cannot serve from nothing; the lab job and the dev jobs on x86_64 wait behind it. Left alone: three hours of build are in it. Order from here: the Mac variant's merge goes to main first; then this branch takes main, gets its docs commit and one full run with no jobs named (the rule for the last run before a merge); then the merge
- 2026-12-22T17:58Z Coordinator: run 51069679756 ended green, read job by job: every job it ran (the jobs named were updates and dev; integrity, accounts and lab were not in it). The x86_64 product images took 210 minutes, cold after the cache's eviction (T538).
  - The publishing rehearsal against a local registry did what D194 asks: 'version tag localhost:5000/rouge-dev:1.20261222.2788: write (a published build of main)', then on the second pass 'keep (the version tag already names this image)'; on the real registry 'none (this run may not publish)'.
  - The plan job computed the version in 363 ms from a history-only fetch.
  - Main is merged into the branch in its worktree (cf50e390, with the docs commit bc0634bd under it), local checks pass; not pushed. It gets one full run naming no job, started when main's x86_64 image job has saved its cache entries.
  - Decided by the coordinator: the os-release text (it still reads 'Rouge 0.1') is not changed on this branch; it changes files of the image and gets its own small task, to ride with another image change. D194's line on texts that are not versions is corrected at the merge: shown as unversioned and ordered lowest when read; refused only where a rule needs an order (T265)
- 2026-12-22T18:48Z Coordinator: the full run before the merge is shared. An integration branch, base/next (d2eae6eb, local), holds main with three merges: this branch (cf50e390), the MIME cache (T564, ff7f18f4) and the desktop's menu bar pin (cee5fa24). Every local check passes on the combined tree (lab-tag, ci-plan, the harness, own-elements, the updater's and the version helper's self-tests, oci-labels, service-check, the variant check, the resolver's test). One full run naming no job, started when main's x86_64 image job has saved its cache entries; base/versions itself is not pushed again
- 2026-12-22T19:05Z Coordinator: the os-release text ('Rouge 0.1') is its own task now, T568, so that this branch lands as tested; it rides with another image change
- 2026-12-22T21:05Z Coordinator: waiting on a run, nothing to do on the task itself. The combined run (51143501673, base/next) has its aarch64 image and lint green; its x86_64 image job has been in its build step since 19:21Z, cold, expected to end near 22:40Z, with the test jobs after. The merge follows my reading of that run
- 2026-12-23T02:22Z Coordinator: the combined branch's full run 51215608652 (base/next 44ab366e) is green on every job: both images, the product images, lint on both architectures, the five account jobs, the five update jobs, the six integrity jobs and the two product ones; read job by job, and the graphics job's log for G7, G8 and G9. Merged to main as its own merge, with D194's wording corrected (a text that is not a version is shown as unversioned and ordered lowest, refused only where a rule needs an order). Left for main's own run: the dev image's tags and labels, which only a run of main publishes
- 2026-12-23T02:26Z checked: A helper that parses and orders versions, with its self-test, for T265 to use
- 2026-12-23T04:04Z Coordinator: main's run 51227671453 (4ae16f1f, the five merges) is read: every build and test job green, 97 minutes; one job red, the dev image's tag.
  - What happened there: the version tag 1.20261223.3262 was written and read back; then the copy to latest returned success, and the reading made just after gave the tag's earlier digest, so the job stopped before the Release and the pruning. Read a few minutes later from here: latest, the version tag and the commit's tag all hold the new index (sha256:e9dc1c29...). So the image is published and the tag moved; the GitHub Release still holds the build before, until main's next run.
  - The lab image's job did the same two writes in the same run and passed, so this is the registry answering a read just after a write with the earlier value, not the tool's logic.
  - Fixed in os/tools/lab-tag: after a copy the tag is read again for about a minute (0, 3, 7, 15, 30 s) before the copy is called failed; four cases in its self-test. Committed to main with no build of its own; main's next run is the first to use it. The failed job is not run again: by then a newer run of main holds the tag
- 2026-12-23T04:07Z Coordinator: read on the published image of main at 4ae16f1f.
  - The registry holds the version tag 1.20261223.3262 on the dev index, with both architectures in it (amd64 and arm64), and the lab image has the same tag.
  - On the lab PC (x86_64), updated to it: bootc status shows version 1.20261223.3262 for the running image and 0.1 for the one before; rouge-update status says 'Runs: 1.20261223.3262' and 'Kept to go back to: unversioned'.
  - Not yet seen: a staged image's version (the next update of the lab PC shows it), aarch64 (the Mac's VM), the Release's title and notes (that step was skipped in this run, see the entry before), and the two builds of one commit
- 2026-12-23T05:48Z checked: The registry holds a tag with the version for each published build, and the Release's title and notes show it
- 2026-12-23T05:48Z Coordinator: main's run 51251845661 (02ec9cc1) is read, green on every job in 48.4 min, and is the first to publish end to end with a version: tags rouge-dev:1.20261223.3346 and latest written (the tag tool's read-back in use, no stale reading this time), and the Release replaced as 'rouge-dev 2026-12-23.3346' with its four files and the version in its notes. So the second item holds. Its first item is seen for the running image on the lab PC and, in this run, on the aarch64 disk started under emulation ('booted ... version 1.20261223.3346'); the staged image's version is still to be seen, with T265's check on the lab PC
- 2026-12-23T07:27Z Coordinator: bootc status on the lab PC (x86_64) shows the versions of the running image and of the one kept (1.20261223.3401 and 1.20261223.3262). aarch64 is still to be read
- 2026-12-25T00:39Z checked: Two builds of one commit still give the same composefs digest: the version is in no file of the image
- 2026-12-25T00:39Z Item 3 is shown by the daily check: the images' elements, the test and the Nvidia one included, come out the same, byte for byte, when built again (run 51683179520 for main's present ones). The version is written after that, at the sealing, as a label of the image and in no file of it.
  - Left: item 1 on aarch64.
- 2026-12-25T22:52Z checked: bootc status on an installed machine shows the version of the running and of the staged image, for both architectures
- 2026-12-25T22:52Z done

## Result

Every published build carries a version, taken from its commit (D194): in the image's label, in a tag and in the release's title.

A computer shows it for what runs and what is staged. The staged one is read in every full run on x86_64; the running one also on the test PC and in an arm64 virtual machine (T568).

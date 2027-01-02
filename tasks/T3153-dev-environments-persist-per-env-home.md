---
id: T3153
title: Dev environments: persist per-env home and Homebrew across container resets
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:00Z
parent: T2937
---

## Goal

Persist each dev environment's home directory (and Homebrew installation/config) outside the container's disposable rootfs layer so a user can reset or refresh an environment's container image while keeping their shell dotfiles, tool configs, and Homebrew software intact.

The owner, 2027-01-01: "Also, we probably want to persist the user's home in the dev env, so that they can reset the env and still keep their brew software + config."

Scope (OS design + Apps Settings Reset action):
- Store each environment's persistent home (and Homebrew prefix — e.g. /home/linuxbrew/.linuxbrew or ~/.linuxbrew matching rouge-toolbox-* images) in a dedicated host directory under that environment's own storage folder, bind-mounted into the container on every start (separate from the host's ~/files; still 100% isolated from the host account).
- Add a Reset operation on com.rougeos.Environments (recreating the container from the latest/selected image while preserving the persistent home + Homebrew directory), distinct from Remove (which deletes everything including persistent home).
- Coordinate with Apps for the Reset action/confirmation in Settings once the service call is designed.

## Done when

- [ ] Each dev environment bind-mounts a persistent per-environment home (and Homebrew prefix) stored outside the container overlay, isolated from the host ~/files
- [ ] Reset recreates the container from the base image while preserving dotfiles, config, and Homebrew packages; Remove wipes everything
- [ ] Documented in specs/43-dev-environments.md, wired into Settings (Apps follow-up), and verified end-to-end on both architectures

## Log

- 2027-01-02T00:19Z UI requirement (owner, 2027-01-01): 'We also need a button in the settings to rebuild an env.' Settings' environment page needs a 'Rebuild' button (calling the OS Reset/Rebuild method to recreate the container from its base image while keeping the persistent per-env home + Homebrew intact, with a clear confirmation explaining what stays vs what resets).
- 2027-01-02T00:20Z The design is tried on real containers of our three images first: home and Homebrew in a lasting folder, the rest made anew. Intended: environments of today keep their home; the old one stays usable until the new one is ready; the button is called Rebuild.
- 2027-01-02T01:26Z started
- 2027-01-02T01:26Z Design tried and written (private draft, build/t3152/design-t3153.md): home and /home/linuxbrew in folders beside the record; with Homebrew installed and a package run, a container thrown away and made anew runs it again on all three images (arm64, plain Podman). None of the three images has Homebrew. Not built.
- 2027-01-02T02:29Z started
- 2027-01-02T02:29Z Designed, and building starts.
  - The home and Homebrew of an environment get a place of their own beside its record. A rebuild keeps them, with the folders and the links.
  - Rebuild downloads the newest build of the same image, starts it beside the old one, and only then changes over. The old one stays usable until then. If anything fails before, nothing has changed.
  - What was installed with apt or dnf goes at a rebuild. The button says so first.
  - Existing environments move by themselves at their next start, so nothing in them is lost.
  - Tried by hand with our three images on Arm: an installed Homebrew package still ran after the container was thrown away and made anew.
  - Two choices: Rebuild does not also offer to erase the home (removing the environment does), and it keeps the image that the person picked.
- 2027-01-02T02:33Z Started. Design read; building in four steps: kept folders, the move of existing environments, Rebuild, docs and tests.
- 2027-01-02T02:42Z Step A committed: a new environment keeps its home and Homebrew beside its record, and Remove renames the environment's folder aside and deletes it after, without following links, 100,000 folders deep included.
- 2027-01-02T02:45Z Step B committed: existing environments move at their next start. A move ended at each of eight steps, with the engine killed after, lost nothing; a copy that fails leaves the environment as it was.
- 2027-01-02T03:41Z Rebuild and CancelRebuild are committed, and the interface file and the README. The whole engine test ran once: all rows passed but one old one about a removal that was cut off, which expected the old behaviour; it was rewritten and passes. That row also found a real fault: a folder that may not be moved was not emptied. Fixed. Next: show each new row failing without its repair, and a removal of a million files.
- 2027-01-02T04:13Z Each new row was seen failing with its repair taken out (a few rows first ran on a stale build and were run again). Now running on a clean build: unit tests, the whole engine test, and a removal of a million files.
- 2027-01-02T05:01Z Done and ready to be read. On a clean build the unit tests and the whole engine test pass; one check that needs a Rouge image was skipped. Removing a million small files takes 7 seconds. The first try of that failed because the test made the files as the administrator account; the test was fixed. Not checked: x86_64, a real power cut, a full disk, real Homebrew and real image updates.
- 2027-01-02T05:01Z Built: an environment keeps its home and Homebrew beside it, and can be rebuilt. The coordinator reads it now.
- 2027-01-02T05:02Z Read whole by the coordinator, and good. Two changes first: whether a kept home may be thrown away must not hang on a small file that could be lost, and ending many terminals at a rebuild gets one time limit.
  - Then both outside readings.
- 2027-01-02T05:03Z Starting the two changes from the coordinator's reading: no small file may give leave to delete the kept home, and one time limit for ending all sessions.
- 2027-01-02T05:10Z Both changes are committed: the kept folder being there is now the only word for it, and ending sessions has one limit. The new row was seen failing on the program as it was before. Unit tests and the affected rows pass; the whole engine test is running.
- 2027-01-02T05:32Z Both changes from the reading are in, and the branch has the joint branch of images 46 and 47 merged. The whole engine test passes on the change before the merge; after the merge the source checks and unit tests pass. Ready for the outside readings.
- 2027-01-02T05:33Z Both changes are made and read, all 68 checks of the engine pass, and it is joined with images 46 and 47. Both outside readings have begun.
- 2027-01-02T05:43Z Both outside readings are in and judged. Their review points are being repaired; making the new container and putting it in place become one step that nothing else can get into.
- 2027-01-02T05:59Z The review points A to L are built and committed, with rows for them. Unit tests, clippy and the source checks pass. The whole engine test is running.
- 2027-01-02T06:30Z All review points are in. The whole engine test passes on the final commit; one check that needs a Rouge image was skipped. The new rows and the lock test were seen failing without their repairs.
- 2027-01-02T06:46Z Rebuild with the home and Homebrew kept: read whole by the coordinator, with two rounds of outside reading, all points repaired (base/env-rebuild d6928c1ef4).
  - The move of an older environment and a rebuild can be cut off at any step without losing the home, as far as read and tested; a real power cut and a full disk are not tried yet.
  - It goes into image 48, after the last engine rows have run again.
- 2027-01-02T06:49Z The last three small repairs are committed. Unit tests, clippy, source checks and the rows for the move and the rebuild pass; the whole engine test was not run again.
- 2027-01-02T07:15Z In image 48 (067bec1dd1), with desktop 98; its full run has begun. The button in Settings is the apps coordinator's part.
- 2027-01-02T08:35Z Image 48 (run 53264906420) on a virtual Mac, Arm with 16 KiB pages: checks begun.
- 2027-01-02T09:12Z On image 48 (virtual Mac, 16 KiB pages), as a person: Homebrew and a package, a file in the home and an alias stayed over a Rebuild; the container was new; a linked app still ran commands in it; Remove took record, home, Homebrew, store and processes and left the person's folder. By the service's calls, no Settings button.
- 2027-01-02T10:00Z Image 48, virtual Mac: packaged-app delivery tests DL6, DL7, DL8 and DL10 pass.

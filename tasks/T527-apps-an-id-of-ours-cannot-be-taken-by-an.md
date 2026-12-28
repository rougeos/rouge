---
id: T527
title: Apps: an id of ours cannot be taken by an app from another source (bus name and permission grants)
status: done
owner: our-apps agent
area: os
created: 2026-12-22
updated: 2026-12-28T13:56Z
---

## Goal

Raised by the desktop's outside review of the app-launch code (T486, D225): a Flatpak app owns its own id on the session bus by default. So an app installed from any remote under an id that one of OUR apps has (the Files app's id, say, or any id in our namespace) would own that name, and a launch meant for ours would reach it, or ours could not be reached.

Flatpak has no rule that ties an id to where an app came from. The same gap lets such an app take the grants the image's permission ceiling writes for that id (D190): the ceiling is keyed by id.

To design and build, with the delivery work (T245, T515) because 'our source' must exist first:

- a reserved namespace of ids (ours) and the image's list of system app ids;
- the rule: an app under a reserved id runs only when it comes from the image's read-only installation or from our own signed source; from anywhere else it is not installed, and if it is there anyway it does not start;
- where the rule is enforced: at install by the store, and at start by the patched Flatpak's ceiling, which is the one place every start passes.

## Done when

- [x] The reserved namespace and where the list lives, written into spec 03
- [x] An app under a reserved id from another source: refused at start by the ceiling, shown by a test on the image
- [x] The same app cannot take the ceiling's grants of the real one, shown by a test
- [x] The apps and desktop coordinators told what the store and the launcher may rely on

## Log

- 2026-12-22T15:18Z Coordinator: the namespace of our ids is not decided: 'io.rouge' in the prototypes is a placeholder, and the desktop coordinator has put the question to the owner as T528 (it should be a domain the project holds; changing it after a release is a migration). So here the reserved namespace is a value the image carries, read by the ceiling and the store, never a constant in code
- 2026-12-22T15:45Z Coordinator: the namespace is answered (the owner, T528, D227): 'For now: com.rougeos'. Read in T528 itself. It stays a value the image carries, since 'for now' means it is asked again before a first release
- 2026-12-23T03:43Z Coordinator: the desktop's task T609 (the compositor telling a sandboxed client apart, and which protocols each kind is offered) needs this task's start-time rule: once no app from another source can start under a reserved id, the id the sandbox hands the compositor can be trusted, and the compositor needs no second mark. The half that needs no signed source (an app under a reserved id that is not from the image's read-only installation is refused at start) can be built before the delivery work, and is moved up to go with T609 when its design is read
- 2026-12-23T14:44Z assigned: our-apps agent
- 2026-12-23T14:44Z started: designed together with T515, one page for both
- 2026-12-23T15:16Z The first half is designed, on one page with T515. No code yet.
  - The list of our namespaces is a file in the image. Our Flatpak reads it at every start, and at every install.
  - An app under one of our ids starts only from the image's installation, with its platform and extensions from there too.
  - It needs no signed source and not the image's installation either, so it can be built first, after T782. The desktop's T609 waits for it.
  - A developer's packaged build of one of our apps will need an id outside our namespace: a task for Kit, once the page is accepted.
- 2026-12-23T15:17Z The design is accepted by the coordinator. Building the first half on base/reserved-ids: a Flatpak patch of its own (0007), its lint and its tests.
- 2026-12-23T15:17Z OS coordinator: the first half is in work on base/reserved-ids. The list of our ids is a file in the image; a wrong copy under one of them does not start, and the next sign-in removes it. Both outside readings before it lands.
- 2026-12-23T15:43Z Patch 0007 (ids kept for the image's own apps) is written; it is being compiled for the first time.
  - Test F14 is written: installs, starts by command, library and portal, a stand-in for the image's installation, lists that cannot be read.
  - The delivery tests (DL) put a list of their own over the image's.
  - The pages for services, apps and the ceiling are written.
  - Next: the Flatpak suite in a VM on the Mac with the patched build.
- 2026-12-23T16:31Z The whole Flatpak part passes in a VM on the Mac, with the patched build put over the image's own: 14 results, none failed.
  - F14 is new: a wrong copy under one of our ids starts by no way (command, library, portal, with a grant), and none is installed or updated. A stand-in for the image's installation starts, with its own platform and extensions only.
  - With a list that cannot be read, the image's app starts and no other.
  - Committed on base/reserved-ids, not pushed. The delivery tests (DL) are running with the new build now.
- 2026-12-23T16:35Z The delivery run waited 6 minutes for a slot that my own finished run still held.
  - os/tools/mac-vm lets go of a slot by removing a file on the Mac, and the Linux machine went on seeing that file. Removed from inside the machine, the slot was free at once. My scripts now do both; the tool itself should too.
- 2026-12-23T16:41Z The delivery tests (DL1 to DL3) pass with the new build too, on the Mac's VM (aarch64).
  - The branch base/reserved-ids is ready to push: two commits, one conflict to expect with T704 (one line of flatpak-config.bst). Waiting for the coordinator's word, since three image jobs are in line.
  - Not tried yet: x86_64, and Flatpak built by the image's own element.
- 2026-12-23T16:44Z The coordinator accepts the first half. Three small changes before the one push:
  - What an app would get no longer tells an app's own names as refused (T782's part).
  - The two messages lose their last sentence until the step at sign-in exists.
  - A correction in flatpak-ceiling.md on remote-info with two installations.
- 2026-12-23T17:01Z Pushed to base/reserved-ids with main merged, for a full run.
  - An app's own names are no longer told as refused; the messages no longer name the step at sign-in; the text on two installations is corrected.
  - One rule more: no other app follows a kept id as its new name, neither by an install nor with its data.
  - The two tests are F17 and F18 now (written here as F14 and F15 before): F14 to F16 belong to other tasks.
  - On an arm64 machine with this Flatpak put over the image's: the whole Flatpak part, 14 results and none failed, and DL1 to DL3. The new numbers came after that run and change no check.
  - Not tried yet: x86_64, and Flatpak as the image builds it. The run does both.
- 2026-12-23T17:06Z The first push started no run: a work branch has to be named in base.yml, and this one was not.
  - It is named now (removed at the merge), pushed again; run 51389551251 is in progress, a full one.
  - Two branches that land first start the tests' Flatpak app by its old id in new lines of os/tests/integrity.py, which no merge conflict shows: base/portal-service in the portal's check, base/desktop-pin4 in G12. It is org.rouge.Test.Wayland here.
- 2026-12-23T17:13Z Two wrong or missing words of the refusals are corrected, from an outside reading: a branch that the image does not have is named as such, and a list that cannot be read is said there too.
  - F17 has a check for the first and passes on an arm64 machine. Committed, not pushed: it waits for the run and the other readings, then goes in one push.
- 2026-12-23T17:44Z The second reader's points are repaired, locally: nothing is pushed until the third reader is done.
  - The rule for kept ids and the rule for an app's own names are both tightened; the pages say how.
  - New checks: the image's lint compares each session service's file name with its name, and G3 looks at the names owned in a real session.
  - On the Mac's machine: the Flatpak tests 14 results, none failed; DL1 to DL3, G3 and G5 pass. G3 was also seen to fail when a name is missing from the list.
- 2026-12-23T17:58Z The full run 51389551251 of the pushed branch (1c34e0d43) is green, 50 minutes.
  - 163 results: 157 pass, 6 only recorded, none failed. F17 and F18 pass.
  - It does not hold the two later commits, which are local until the third reader is done.
- 2026-12-24T00:19Z The third reader is done; what it asked for is on base/reserved-ids, with main merged in, in one push (8fcff2001).
  - The rules for the kept ids and for what no app is given are tightened, and the pages say how.
  - On the Mac's machine: the Flatpak tests pass but F14 and F15, which test services that its older image does not have.
  - The App Store service's own tests need the list of kept ids at build time; its element now has it, and all 35 pass.
  - A full run is going. T527 does not merge yet: one point is with the coordinator.
- 2026-12-24T00:45Z Nothing is installed for the whole machine: the helper is not in the image. Built and tried on a local machine, not pushed: the full run 51471874879 is still going.
- 2026-12-24T01:11Z Run 51471874879: G3 and G5 pass. G12 fails on its own pattern: the test app's old id was still written there. Fixed on the branch, not pushed; the other groups are still going.
- 2026-12-24T01:23Z Run 51471874879 read: 171 results, 164 pass, 6 only recorded, 1 fails.
  - G3, G5, F14, F15, F17, F18 and DL1 to DL4 pass.
  - G12 fails on its own pattern, which had the old id of the test app; fixed on the branch.
  - Main merged locally. Nothing pushed since that run.
- 2026-12-24T01:43Z The image has no source for the whole machine: an account has one Flathub, its own. F1 and F2 check it, and F2 fails with the source put back.
  - Numbers: with the helper left out, 13 system users and their groups move up by one.
  - Checked in a virtual machine with four accounts signed in: every file on the lasting mounts (the machine folder and its encrypted area, the store of homes, the open homes), its owner, its group and its access lists.
  - None belongs to one of the 13. The only system groups found are those of the test image journal, and they do not move.
- 2026-12-24T01:55Z Pushed 918308960, with main merged: one full run, 51486591559.
  - The local Flatpak part passes, but for F14 and F15, which the older local image cannot judge.
- 2026-12-24T02:07Z The full run of 918308960 stopped in the image jobs after ten minutes; no test ran.
  - Three builds (Flatpak's settings, the delivery repository, the App Store's service) use grep, gzip or sed without naming them. They had them only through polkit, which Flatpak's element no longer needs.
  - The image itself lacks nothing: compared by BuildStream's graph before and after.
  - Each of the three now names what it uses. Two are being built locally before the next push; the third needs the whole framework and is checked by its graph.
- 2026-12-24T02:14Z The three builds name their tools. Built locally with BuildStream (aarch64): Flatpak, its settings, and the App Store's service, whose 37 tests pass; the built Flatpak has no file of the helper.
  - Not built locally: the delivery repository (it needs the whole framework); its graph has the tool again.
  - Main merged (T1107). Pushed as 4dfeb8131, full run 51489536684.
- 2026-12-24T03:14Z Full run 51489536684 of 4dfeb8131: every image, lint, accounts and integrity job is green; one test of the updates group failed, R3 (a power cut while room is taken back for an update).
  - Green among the rest: F1, F2, F12, F14, F15, F17, F18, G3, G5, G12, G15, DL1 to DL4, and on all five images the check that nothing is installed for the whole machine.
  - R3: the data read back whole, scrub had 0 uncorrectable, no device counter was raised, and the update then went in. It failed because scrub did not say 'no errors found'; the test keeps only scrub's last two lines, so what scrub found is not known.
  - Likely: the backup copy of btrfs's superblock one commit behind, as a cut between its two writes leaves it. Made by hand in an image file, that gives the same lines (super=1), and the next commit clears it.
  - R3 passed in nine other runs, three of them with T1107. Nothing of this branch is in what R3 runs.
  - The failed job alone is started again (second attempt).
- 2026-12-24T03:33Z Second attempt of the failed job: all nine tests of that part pass, R3 among them, and run 51489536684 is green for 4dfeb8131.
  - R3 is so an intermittent failure: one in eleven runs read. What scrub found in the first attempt stays unknown.
- 2026-12-24T03:34Z R3's failure is T1199's, already fixed on main: a check beside a commit, or a copy one commit behind; which of the two it was is not known.
  - Main merges into the branch without a conflict (tried, not pushed); T1142 has landed, so this branch takes its test changes at that merge.
- 2026-12-24T03:34Z OS coordinator: run 51489536684 is green on its second attempt, every group. It does not land yet: one point of its review is open and stays with the coordinator.
  - Once it is settled: main merged in, one push, one full run, since the test changes of T1142 and this branch have not run together.
- 2026-12-24T05:14Z blocked: It waits for the coordinator: the last point of its review is not settled. The branch is green and rests until then.
- 2026-12-28T04:09Z The lead coordinator reviews the last open point itself. Once the sixteenth joint branch is on main, the branch is brought up to date and tested again.
- 2026-12-28T04:12Z unblocked
- 2026-12-28T04:12Z The lead coordinator has reviewed the last open point and decided it: the patch holds with one change, a stricter check of the files that an app brings along, with tests. In work; then the branch is brought up to date once the sixteenth joint branch is on main.
- 2026-12-28T04:12Z Work goes on: the files that an app brings along are checked strictly, and a service file is written anew. In Flatpak's patch 0007, with its tests; not pushed until the split of the test files is on main.
- 2026-12-28T04:46Z One change is being finished; the coordinator says when the branch goes on.
- 2026-12-28T06:30Z The branch base/app-ids is ready and has main merged in; the coordinator has read it.
  - In a virtual machine on aarch64, over the last test image: the Flatpak tests pass, and so do the session tests with the renamed test apps.
  - Being tested now: three red checks, to see whether they come from this trial's own setup (no network, no PC speaker).
- 2026-12-28T06:32Z The change is read whole by the coordinator and approved by the lead coordinator. It is pushed, and its full run starts.
  - What it brings: an app under an id of ours is installed and started from the image's own installation only, nothing is installed for the whole machine, and no app owns a name that a program of the image owns.
- 2026-12-28T06:35Z base/app-ids is pushed with main merged in (7b65ab8f8); its full run is 52240557752.
  - One test was corrected before the push: G14 has two music players and took the first by name, and the test app's new name had changed the order.
- 2026-12-28T06:41Z The full run on base/app-ids is 52240557752. What an app signed by our own key may do is T2312, a task of its own.
- 2026-12-28T06:52Z Local tests on the ARM build machine: all of the Flatpak part and the session groups pass, apart from three rows. One was the test's own wording and is repaired in the pushed branch; one needs a PC speaker, which that machine has not; for the third the machine's missing network is the likely reason, and the full run decides.
- 2026-12-28T07:51Z Full run 52240557752 of 7b65ab8f8: every x86_64 test job that has ended is green, and the tests of this task are among them (F1 to F3, F14, F17, F18, G3, G10, G14, G16, G24, DL1 to DL5, the check of each image).
  - The three checks that were red on the Mac pass there: they came from that trial's setup.
  - Still running: one job of the updates group, and the aarch64 image, which is built from scratch.
- 2026-12-28T07:56Z In the seventeenth joint branch. The full run has no red row: 434 rows on x86_64, 429 passed and 5 only recorded; the aarch64 image is still building.
- 2026-12-28T09:36Z blocked: Built, and in the seventeenth joint branch. Its run is green on x86_64; the ARM image of that run is still being built. Then it lands with the seventeenth.
- 2026-12-28T11:19Z Run 52240557752: everything on x86_64 is green; the aarch64 image ran out of its time (161 minutes left for the build, after 1 h 50 min for Node and the framework). Nothing it built failed.
  - 218 elements were built, the kernel among them, and are in the branch's cache. Mesa and the network service were under way at the end, and our other services and the images were still to come.
  - The sentence on how our apps are updated is on the branch. Whether the aarch64 job runs again is asked of the coordinator.
- 2026-12-28T11:22Z x86_64 is green (run 52240557752). The aarch64 image and its lint are read in the full run of the seventeenth joint branch, which takes in 988dca24c; there is no second run of this branch.
- 2026-12-28T13:56Z checked: The reserved namespace and where the list lives, written into spec 03
- 2026-12-28T13:56Z checked: An app under a reserved id from another source: refused at start by the ceiling, shown by a test on the image
- 2026-12-28T13:56Z checked: The same app cannot take the ceiling's grants of the real one, shown by a test
- 2026-12-28T13:56Z checked: The apps and desktop coordinators told what the store and the launcher may rely on
- 2026-12-28T13:56Z done

## Result

On main with the seventeenth joint branch. An id of ours is refused to an app from any other source, at its install and at its start, and such an app gets none of the real one's permissions. Seen on the image (F17, F18).

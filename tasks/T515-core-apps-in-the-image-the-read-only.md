---
id: T515
title: Core apps in the image: the read-only installation and the step at sign-in that removes an older copy
status: in-progress
owner: t515-signin
area: os
created: 2026-12-22
updated: 2026-12-31T04:34Z
blocked: Waits for the first of our own apps in the image, which the Apps area prepares. Then two images whose app versions differ can be compared.
---

## Goal

Our core apps ship inside the OS image as Flatpaks (D191), and the owner has chosen how the image's copy comes to run (D403): an account's copy that is not newer than the image's is deleted at sign-in, data kept.

This task builds that, in order:

- the read-only Flatpak installation in the image, built from our own freedesktop-sdk pin so that its files are the image's (the trial measured about 50 MiB of growth), holding the platform, its graphics extension, the framework extension (D402) and a first app;
- the step at sign-in that deletes an account's copy of an app, a runtime or an extension when it is not newer than the image's, and never its data;
- the rule the store will keep, written where the apps coordinator builds against it.

It waits for a first app of ours that exists as a Flatpak, and for where apps are served from (T245, point B).

## Done when

- [ ] An image with the read-only installation: its size, the installer's size, and a new account starting an app with no network, on both architectures
- [ ] A real update between two images whose app versions differ: the newer runs after sign-in, and the app's data is there
- [ ] Going back to the older image: the older copy runs, nothing fails
- [x] The sign-in step's time measured with ten apps in the account; a test that it never removes data
- [x] The apps and desktop coordinators told what the store must keep to

## Log

- 2026-12-23T12:38Z Coordinator: found while building the apps service (T807): to tell whether a source's build is newer than the image's own copy, two things are needed. The image's copy keeps the date it was published with, not the build's fixed date; and Flatpak's library gives the date of the source's newest build (a small addition beside T782's). Until then the service says it does not know
- 2026-12-23T14:44Z assigned: our-apps agent
- 2026-12-23T14:44Z Coordinator: started for the night of 2026-12-23 as a written design, together with T527, since both decide what an app of ours is on the image. No build before the page is read. The first half of T527 (an app under one of our ids that does not come from the image does not start) needs no signed source, and the desktop's T609 waits for it.
- 2026-12-23T14:44Z started: reading for the design page: the image's installation, the step at sign-in, reserved ids
- 2026-12-23T15:00Z Tried with stock Flatpak 1.18.6 on a small stand-in (ten small apps, their runtime): the installation can be made offline, as a build does.
  - A piece keeps the date it was exported with when it is installed.
  - Flatpak lists, reads and starts the apps with the repository's copy of the files left out.
  - Next: what the step at sign-in costs, and what a cut leaves.
- 2026-12-23T15:16Z The design page for this task and T527 is written, for the coordinator to read. No code yet.
  - With ten older copies in an account the step took 1.7 to 1.9 s, with none 10 ms (stock Flatpak, small stand-in apps, aarch64).
  - Cut at 24 moments, it never left an app that does not start. It can leave files behind, so the step has to notice an earlier cut and clean up.
  - The date: proposed that the build gives it and publishing keeps it, so that the two copies can be compared.
  - Not tried: the real platform in an image, x86_64, a power cut.
- 2026-12-23T15:17Z OS coordinator: the design page is read and accepted, six stages.
  - The image carries an installation that nobody can write to. An account has our apps at once, with no copy of its own.
  - At sign-in a small step removes an account's older copy. It cannot see the apps' data.
  - First comes the rule of T527: our Flatpak starts an app under one of our ids only from the image. It is in work now. The installation itself follows the desktop's pin (T704).
- 2026-12-23T15:17Z The design is accepted by the coordinator. T527's first half is built first; the installation in the image starts when T704 has landed.
- 2026-12-23T16:41Z Its first stage (the ids kept for the image's own apps) is built and passes in a VM; see T527. The next stage waits for T704.
- 2026-12-23T17:08Z For stage 2, a page on how the image's own Files keeps its id as a Flatpak: the start rule keeps it for an app of the image's installation, and the image's own service file stays, because it starts Files through its unit.
  - Not needed for the first app of stage 2. To try before Files moves: whether its unit still follows it once Flatpak has put it in a scope.
- 2026-12-24T03:13Z Full run 51489536684 on 4dfeb8131: green on every job but one test, R3 (a power cut during an update's room), which this branch does not touch (T1199). The branch still waits for its open review point; it gets a new full run on top of main before it lands.
- 2026-12-24T04:53Z blocked: Waits for its first stage, T527, which is built and tested and has one review point open with the coordinator. The second stage starts when that is on main.
- 2026-12-28T11:19Z blocked: Waits for the seventeenth joint branch, which has its first stage (T527). Then the second stage starts.
- 2026-12-28T13:56Z unblocked
- 2026-12-28T13:56Z Its first stage (T527) is on main with the seventeenth joint branch. The second stage, the image's own installation, can start.
- 2026-12-28T14:18Z started
- 2026-12-28T14:41Z assigned: t-settings-image
- 2026-12-28T14:41Z Second stage, first measurements.
  - The public cache has none of the Platform's three image elements at our pin, for either architecture. Their inputs are all in the image already, so building them is assembly only; not timed.
  - Flathub's Platform 26.08 is built from our very pin. Against the published arm64 image, 93% of its bytes are files the image has, and all of its translations. With hard links the extra download would be about 80 MiB at most, not 380.
  - The launcher and the other shell programs would not list apps from an installation of the image: they get no XDG_DATA_DIRS, and the framework's list of app folders does not name it. It needs a small change in Kit.
- 2026-12-28T14:53Z Built the element and checks on base/core-apps (not pushed): delivery/core.bst, hard links into the image, G34, U1. Not run: nothing was built yet, it needs a CI run.
- 2026-12-28T14:58Z Pushed base/core-apps (11b47e07f) for its first run: the image with the app installation, both architectures, G7 and U1, DL1 to DL5.
- 2026-12-28T15:23Z The first run stopped where the element called grep, which its sandbox lacks (find too). Both replaced by the shell, the commands run in a root holding only the build dependencies' tools, and pushed again.
- 2026-12-28T16:15Z The second run stopped because the element lacked the list of kept ids; with it, the installation must be made at its own path. The element is now a script element, built here in BuildStream with stand-ins for the Platform and the app repository, and pushed again.
- 2026-12-28T17:14Z The image run 52339330723 stopped before its tests: the image's own seal does not match after import on x86_64, and a check of what the image must not have trips over a file of the apps' runtime on aarch64. Both are being repaired.
- 2026-12-28T18:54Z Its image is being built since 18:42Z (run 52360606186), on the state that lands tonight.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:27Z On the first image with the core apps in it, all rows of G34 are right but one, and that one is the test's own fault: it ran the app with a home folder that nobody can write to. The repair is on the branch and runs again on the same image.
- 2026-12-28T20:52Z Stage 2 green on the image: base/core-apps 7c211ffd0a. Images of run 52366986088 green; G7 by hand (52378960584) 20 results, none failed, G34 whole; DL1 to DL5 by hand (52377302880) green. Not yet: merged to main (it goes through the twenty-second), x86_64 lint, the launcher check with the sample's icon and its picture.
- 2026-12-28T22:20Z Written, not run: G34 also opens the sample app by its name typed in the launcher, with a picture to look at its icon. Local, for the twenty-third. Not yet seen red.
- 2026-12-28T22:20Z Growth of the TEST image's download against an earlier main build: 68 MiB on x86_64, 63 MiB on arm64. No 'Done when' item is fully shown yet.
- 2026-12-28T22:26Z What the Done when items still miss, all shown on x86_64 only so far:
  - 1: installer size; an app start on arm64; a start with the network cut
  - 2: an update between two app versions, the whole test
  - 3: going back to the older image, the whole test
  - 4: the sign-in step is not built (stage 3); no time and no never-removes-data test
  - 5: Apps and desktop not yet told what the store keeps to
- 2026-12-28T22:51Z Stage 2 green in the full run 52393649404: G34, and DL1 to DL5, on x86_64. The TEST image's download is 104 MiB over an earlier main build on x86_64 and 99 MiB on arm64, with all else the twenty-second holds. By hand (52398988542) the launcher lists the sample app with an icon and opens it by name. Items 1 to 5 stay open.
- 2026-12-29T00:02Z checked: The apps and desktop coordinators told what the store must keep to
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). The image has a read-only installation of apps of its own, with one sample app, in the development image. Kit and Apps know what it asks of them.
- 2026-12-29T01:42Z Nobody works on this now. Next, once image 22 is on the test PC: the step at sign-in (stage 3), and its test that it never removes anything of a person's.
- 2026-12-29T03:25Z started
- 2026-12-29T03:25Z Stage 3 (the step at sign-in): a short design page is written for the coordinator; no code yet. Tried on two builds: Flatpak records each piece's commit and date, and the image's apps all carry the build's fixed date, so they need a real one to be told apart.
- 2026-12-29T03:26Z Stage 3 is designed and approved. At sign-in an account's copy of one of our apps is removed when it is not newer than the image's, and its data stays.
  - Not newer is decided by the date of the build, which every image's apps get for real with this.
  - What cannot be judged stays. The platform that other apps use is never touched.
  - Where an account has no such copy, nothing runs at sign-in.
- 2026-12-29T03:26Z Coordinator read the stage 3 page: build it. Worktree and local branch made from the twenty-third joint branch.
- 2026-12-29T04:34Z Stage 3 is built on a local branch: the step at sign-in, its unit tests (red with the rule taken out) and G34's rows, green in a booted container with stand-ins and red without the step. Left: the outside reading, a run on a real image, and the two-image update rows.
- 2026-12-29T04:35Z Stage 3 is written: base/core-apps-signin 76ada2c726 (local). At sign-in an app's older copy in the account goes, so that the image's newer one runs; a newer copy stays. 169 unit tests pass, and 12 rows in a booted container, each red without the step.
  - An outside reader has it now. After that: the whole source check, an image, and an update with two images.
- 2026-12-29T04:40Z The outside reading is in. The rule that decides which copy is newer was found right. The cleaning-up after a removal does more than it needs, so the first question for the next agent is what can be left out of it. Review points are sorted for them.
- 2026-12-29T04:44Z assigned: t515-signin
- 2026-12-29T06:08Z Stage 3: the step at sign-in now leaves the clearing up to Flatpak's own removal; review points repaired. It also gives back the removed copy's room, which the earlier form did not.
  - Checked here: unit tests (170 passed), 12 rows in a booted container, both elements' builds (the image repository with stand-in pieces), check-sources. Local; the image run is next.
- 2026-12-29T06:15Z The step at sign-in is smaller now, read whole by the coordinator and in the branch of the twenty-fifth image. An older copy of one of our apps in an account goes before the session starts, and the image's runs; the person's data stays.
  - Tried in a virtual machine: ten copies gone in 0.15 seconds. A sign-in waits 5 seconds for it at most. Still to see: the same on a real image.
- 2026-12-29T07:55Z Its work is in image 25, which waits for image 24 to land and then for its own full run. No agent is at work on it until then.
- 2026-12-29T09:35Z In the twenty-fifth image; its rows run in that image's full run (52484854570), which is building.
- 2026-12-29T11:06Z Image 25's full run: an older copy of an app goes at sign-in, as wanted. Two rows of the test itself were wrong for an account with no desktop; repaired, and tried again now.
- 2026-12-29T12:10Z Tried in a virtual machine with image 25's step: all 12 rows are true, and all 12 are red with the step taken out. It closes when image 25 is on main.
- 2026-12-29T12:15Z The sign-in step's rows, with the repaired test, run whole on an aarch64 test image in a virtual machine: all true, and red with the step out or replaced.
- 2026-12-29T12:50Z Image 25 is on main, with the step at sign-in that removes an older copy. What is left needs two images whose app versions differ, and the first real apps of ours in the image.
- 2026-12-29T14:30Z Waits for the first of our own apps in the image, which the Apps area prepares. Then the four open points are measured on two images whose app versions differ.
- 2026-12-29T16:10Z blocked: Waits for the first of our own apps in the image, which the Apps area prepares. Then two images whose app versions differ can be compared.
- 2026-12-30T04:31Z Its first real app is Software (T2397), begun now. The waiting was a circle: Apps had already supplied it.
- 2026-12-30T04:31Z started
- 2026-12-31T04:34Z checked: The sign-in step's time measured with ten apps in the account; a test that it never removes data

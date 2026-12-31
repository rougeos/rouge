---
id: T516
title: The store as a Flatpak: can one signed app be given the right to install, safely (D191's second trial)
status: done
owner: os-coordinator
area: os
created: 2026-12-22
updated: 2026-12-31T04:34Z
priority: high
---

## Goal

D191 leaves one trial: can the app store ship as one signed Flatpak that is given more than any other app (the right to install into the account's Flatpak installation), safely?

The owner leaned to a Flatpak 'if it's easy to give a given flatpak (signed) more permissions'. The mechanism would be the permission ceiling's list in the image (D184, D190): one more line for one app id.

To try, on the image in a VM, with a stand-in app: what the store needs to reach to install, update and remove an app for the account; whether that can be given to one app id without giving it the person's whole folder; what an app that takes the store's name or its files could do; and what remains if the account removes the store's update (the image's copy, by D403).

It waits until the apps coordinator starts the store.

## Choice

How the App Store installs apps: three choices of yours.

The design is ready. The store is an ordinary sandboxed app. It cannot install anything itself: it asks one small service of the system, and the service checks where every piece comes from. A store broken by a bad update, or fooled by a page it shows, can then only ask.

a) Does the system ask you at each install?
Lean: yes. A small sheet drawn by the desktop, not by the store, with the app's name, maker and size and one button. Without it, a broken store could fill your account with apps from our sources without a word.

b) Do apps update by themselves, the store too?
Lean: yes, in the background. An update that wants more permissions asks you, as at first start.

c) May a person add another app source, or open a downloaded app file?
Lean: not in the first release. Flathub's catalogue and our own source are there from the start. The command line keeps working for developers.

The part that only reads (what is installed, what an app would get) is being built now and does not depend on your answer.

1. Yes to all three leans (Recommended)
2. Like a), but no sheet: the store's own Install button is enough
3. I answer point by point

## Answer

- 2026-12-23T14:05Z option 3: I answer point by point; a. System doesn't confirm, but we need some validation that the instructions are coming from our signed store. b. Yes. There will be settings for that, but default will be yes. Even downloading updates and staging them so that on next app restart it's the new version. c. Not yet. We'll work on that later. Other thing: I've already mentioned this, but for apps that support it we'll build a system that can snapshot their visual state, restart the app in the background, and therefore achieve a frame perfect app update.

## Done when

- [x] What the store must reach, shown with a stand-in that installs, updates and removes an app
- [x] The narrowest grant that allows it, as a line of the ceiling, with a test that another app id does not get it
- [x] What an impostor could do, tried
- [x] The answer put to the owner and to the apps coordinator; Q212 updated

## Log

- 2026-12-23T12:09Z assigned: t516 agent
- 2026-12-23T12:09Z Coordinator: started, since the App Store has begun and installing waits for this. Stage 1 is a design by reading only: the store with write access, with Flatpak's own host service, with one small service of ours that decides, or in the image outside the sandbox. Stage 2 is the trial in a VM once the design is answered
- 2026-12-23T12:09Z started
- 2026-12-23T12:11Z Read the task, the nine decisions, spec 03, the ceiling, the service guide and the caller check. Now reading Flatpak's source for each claim: installs, transactions, the portal, the host service.
- 2026-12-23T12:19Z Reading done. The design is being written in the untracked build/t516/design.md. The small service holds as the form, with conditions found by trying to break it.
- 2026-12-23T12:19Z Stage 1 is written: the design in the untracked build/t516/design.md. By reading only, nothing was run.
  - The form: a sandboxed store that calls one small service of ours, which decides; the desktop asks for the person's yes.
  - It holds under five conditions, among them T527's start rule before the store gets any line, and updates made by the service and not by the store.
  - The same service would hold the code of T515, T770 and T782.
  - Open: three questions for the owner, some for the desktop and the apps, and what only a trial can show.
- 2026-12-23T12:20Z blocked: The coordinator's answer on the stage 1 design, before the trial in a VM
- 2026-12-23T12:21Z asked: How the App Store installs apps: three choices of yours. The design is ready. The store is an ordinary sandboxed app. It cannot install anything itself: it asks one small service of the system, and the service checks where every piece comes from. A store broken by a bad update, or fooled by a page it shows, can then only ask. a) Does the system ask you at each install? Lean: yes. A small sheet drawn by the desktop, not by the store, with the app's name, maker and size and one button. Without it, a broken store could fill your account with apps from our sources without a word. b) Do apps update by themselves, the store too? Lean: yes, in the background. An update that wants more permissions asks you, as at first start. c) May a person add another app source, or open a downloaded app file? Lean: not in the first release. Flathub's catalogue and our own source are there from the start. The command line keeps working for developers. The part that only reads (what is installed, what an app would get) is being built now and does not depend on your answer. (1: Yes to all three leans (Recommended); 2: Like a), but no sheet: the store's own Install button is enough; 3: I answer point by point)
- 2026-12-23T14:05Z answered: option 3 (I answer point by point); a. System doesn't confirm, but we need some validation that the instructions are coming from our signed store. b. Yes. There will be settings for that, but default will be yes. Even downloading updates and staging them so that on next app restart it's the new version. c. Not yet. We'll work on that later. Other thing: I've already mentioned this, but for apps that support it we'll build a system that can snapshot their visual state, restart the app in the background, and therefore achieve a frame perfect app update.
- 2026-12-23T14:07Z OS coordinator: the owner's answer is recorded as D410.
  - a) No question from the system at an install; the service must know that the request comes from our signed store. So the check of the store's signature, which the design had left open, is now required.
  - b) Apps update by themselves by default, the store too, with a setting. A new version is put beside the running one and is there at the app's next start.
  - c) Other sources and downloaded app files come later.
  - What the coordinator settled within it: a request from the store never erases an app's data; that is asked in Files or Settings.
  - Next: the installing half (stage B) starts when the reading half (T807) has landed.
- 2026-12-23T14:07Z started
- 2026-12-23T14:07Z checked: The answer put to the owner and to the apps coordinator; Q212 updated
- 2026-12-23T14:14Z Coordinator: the interface of the installing half is written and read, and is with the apps and desktop coordinators; no code yet.
  - An install or update is a job of the service: it goes on when the store's window closes, and can be cancelled until the last short step.
  - List names the installed build and each build that is open, so a screen can say that the new version waits for the next start.
  - The service knows our store by what the kernel says is mounted as its code and runtime, not by what a file says. Because an update removes the old build's signature from the account at once, the service keeps a record of the builds it has checked.
- 2026-12-23T15:54Z Coordinator: nobody works on this task itself now, its parts have tasks of their own. The first half of the service (T807) is being read whole, by the coordinator and by both outside harnesses. Installing and updating comes after it lands.
  - The rules for a repeated or lost request are settled in the page: an install names the exact build the person saw, and the same request made twice is the same job.
- 2026-12-23T21:40Z The Store needs to read the catalog and both icon sizes from one version of the local folder. T1063 showed that opening each path afresh could put a new icon beside an old description, even with path checks on both sides.
  - Please check whether the installed Store can read descendants of a held catalog folder through refresh. The trial used descriptor-relative access on Linux. A missing file should be treated as unavailable.
- 2026-12-24T02:16Z The page for stage B (install, update, remove) is read and agreed by the coordinator, with one change: apps with extra data (files that come from their maker's own server) must work when stage B lands. 163 of Flathub's 4,224 apps have it, Chrome, Spotify, VS Code, Slack and Zoom among them.
  - To be tried first: an install in two halves. The first downloads and checks, and cannot see the person's files. The second puts the app in place, and has no network.
  - Order: T1142's run and landing, this trial, the list of reserved ids after T527, then the code.
  - Asked Kit how an app's metadata should name the step of the framework it needs.
- 2026-12-24T02:28Z Tried in a VM (arm64, the test image of run 51387649102, Flatpak 1.18.6 with our patches): an install in two halves works, also for apps with extra data.
  - The first half downloads and checks, and cannot read the person's files. The second has no network, and needs neither the source nor its index.
  - The update, a script that fails, a cut in the second half and a pull that nobody uses were tried too: the app stays the build it was.
  - What the second half has to be told: the whole plan of the first, with the languages that were pulled. By itself Flatpak does not see an extension that was only pulled.
  - The framework's step can be read in the metadata before anything of the app is downloaded. Kit has agreed to the form.
  - Being tried now: a cut in the first half, and what cuts leave on the disk.
- 2026-12-24T02:34Z The trial of an install in two halves is written up for the coordinator (untracked: build/t516/halves-page.md), and the page for stage B follows it.
  - It works for apps with extra data: two published ones and a test package, on arm64. The maker's script saw nothing of the person's and had no network.
  - Proposed for every install, not only for those apps: one way to test, no process with a network ever puts an app in place, and Flatpak's own menu scripts run as they are.
  - The price: the second half can read and change the person's files. It has no network and reaches no service of the session.
  - After a cut: a half download is used by the next one. A folder left by a cut second half has to be taken away by our service, as Flatpak leaves it.
  - Not tried: x86_64, where some makers' scripts are 32-bit programs, an image with T527, and a real power cut.
- 2026-12-24T02:34Z The coordinator has read the trial and agrees: every install and update goes in two halves, with extra data or without.
  - Two additions before the code: the service itself tells the session bus about a new app's services, because the second half cannot; and the first half, the only one with a network, may write only where a download goes and not into installed apps.
- 2026-12-24T02:44Z Two halves for every install and every update: agreed by the coordinator. Two additions tried in the VM and put into the page:
  - The first half writes only in the repository's folder, in its lock file and in a temporary folder of its own. Installed apps and their menu entries are refused to it, and installs, an update and a fresh index went on.
  - A new account's first app: the session's bus does not list the app's name until it is told to read its files again, so the service has to do that. Calling the name works before that too, so the test has to read the list.
- 2026-12-24T02:50Z The removal that was refused at each download is found: it was Flatpak's own lock file, repo-lock.
  - My trial held that file with another kind of lock than Flatpak uses, so Flatpak went on to remove it, and only our rule stopped that. A flatpak started from a terminal could have removed it between two parts of an install, and the download would have failed.
  - Held with Flatpak's own kind of lock, nothing is refused any more, and an install and a removal from a terminal in the middle left it in place. Both pages say so, with a test for it.
- 2026-12-24T02:55Z The first half of the apps service is on main (4c9045705), after run 51485988783: 165 pass, 6 recorded, none failed.
  - Cleaned up: the merged worktree and its local branch, the test VM's disk (13 GB) and old build folders.
  - Now stage B, installing, updating and removing, on a new branch base/apps-install, by the two pages the coordinator read. Unit tests and the VM first; the coordinator reads the difference before the first push.
- 2026-12-24T03:14Z Stage B's code is written on a local branch, nothing pushed. Its unit tests pass (60, on arm64): install, update, update all, remove, cancel and a cut, against a signed source on the machine itself.
  - Not there yet: the units, the element, the guest test and the docs. Not tried yet: the VM.
  - Two sentences of the agreed page were wrong, and the tests showed it:
  - A build that came whole for an update stays after a cancel, and the next update uses it. Only a new app's download goes.
  - Flatpak removes few of the unused runtimes by itself. The service now removes those that no app needs, after each job.
  - The coordinator has the list of names and meanings that differ from the page.
- 2026-12-24T03:14Z Coordinator: stage B's code is written and its own tests pass; 14 names and meanings that differ from the page are agreed. Added: a pulled build that nobody puts in place is let go within a day, and the small helper that speaks to the session's bus does one of three fixed errands and ends.
  - Next: units, element, image test, documents, then the whole difference is read before the first push, by the coordinator and by both outside readers.
- 2026-12-24T03:55Z The first install through the service works in the VM (arm64, main's image of run 51481821788 with this branch's service laid over it).
  - Installed in two halves by a job, seen step by step, and the app starts. One with a script of its maker's too.
  - The rest of the guest test is not green yet: five checks are being looked at.
- 2026-12-24T04:17Z Stage B is written; the guest test holds in the VM (59 of 60, the last one wanted the example answers that it recorded), 63 unit tests hold.
  - A real app of Flathub (Maps, 1.1 GB with its runtime) was installed in 103 s through the service, started and removed.
  - The disk was free again after the removal, but for the source's catalogue.
  - Now: what the largest downloads cost in memory, then the whole difference to the coordinator before the first push.
- 2026-12-24T04:29Z The guest test holds in the VM on arm64: 60 of 60, 17 of them about the jobs.
  - Found and repaired there: the cleaning took away what List knows of newer builds; and the first half was killed at its memory limit when an app needs a large file from its maker's own site (a graphics driver, 400 MB). Its limit is 2 GB now.
  - Not checked yet: x86_64, the element's build, and the list of reserved names (T527 is not on main; a stand-in was used).
  - The whole difference goes to the coordinator now. Nothing is pushed.
- 2026-12-24T04:43Z The second half (install, update, remove, cancel, updates by itself) is read whole by the coordinator and accepted for its first push, with three small points: no swap beside the memory limits, turning updates off also ends the service's own waiting jobs, and a round that cannot be written down is not begun again every ten minutes.
  - It lands in one piece, after a full run and both outside readings.
- 2026-12-24T04:46Z The coordinator read stage B and accepted it for its first push, with three points. They are in, each with a test that fails without it.
  - Turning updates off now cancels the service's own jobs; a round that cannot be written down is not made again every ten minutes; no unit goes on into swap.
  - Pushed once to base/apps-install (233bd69e4): the full run is 51511562864.
  - The last VM run ended after the push, not before: 58 of 60. The two are comparisons with example answers that main changed today (T1188); the VM's image is older than that. The run has the new image.
- 2026-12-24T04:52Z The three repairs before the first push are read and accepted (swap, turning updates off, one round a day also on a full disk). The full run is under way: 51511562864.
  - One more narrowing goes in after it: the half that downloads may write only the parts of the repository that hold what it brings, no longer the sources' settings and keys. So a server that takes it over cannot turn the check of signatures off for later.
  - Not taken: a second check of each build's signature by the half that installs. Wrong contents under a right name would pass it.
  - Both outside readings are started, on the text with the narrowing.
- 2026-12-24T04:56Z The first half can no longer change the sources' keys and settings: it writes only where a download goes. A local commit, not pushed.
  - The first way of writing it would have refused the first install in a new account; found in the VM and repaired before the commit.
  - Seen in the VM: a new account's first download is an install through the service, then an update, both from Flathub.
- 2026-12-24T04:59Z The first outside reading is in: 19 points on correctness; it declined the part on security. The coordinator checked each against the code.
  - Taken: ten or so small ones, and one that a person would notice: a person's install could wait behind the service's own large download.
  - Not taken: refusing a job that cannot be written down, since a removal must work on a full disk; and four that need two rare faults at once.
  - The second reading is under way. The agent gets one list after it.
- 2026-12-24T05:10Z Both outside readings are in, each point checked by the coordinator against the code. One list of sixteen went to the agent: seven on the order and the end of jobs, eight on the two halves, one on the first half's unit.
  - The largest for a person: an install that they ask for waited behind the service's own download. It goes first now.
  - After the repairs: one push, one full run.
- 2026-12-24T05:20Z The full run of the branch failed in the image build, on one unit test: it expects a sample app made a moment ago, and the build machine dates everything 2011. A fault of the test. The repair goes with the sixteen points.
- 2026-12-24T05:21Z Full run 51511562864 is red on both architectures: the image was not built, so no test on a running system has run yet.
  - The element's own build stopped on one unit test. It compared a build's date with the clock, and the build system gives everything a fixed date in 2011. The test now compares with the commit's own time; the service was not at fault.
  - The whole suite now also passes with the build system's variables: 78 and 2 tests, clippy clean.
  - The review list: points 1 to 15 are written and committed on the branch, not pushed. Each of 1 to 9 and 11 has a test that was seen failing without its repair.
  - Next: a trial in the VM of the first half's filter (point 16).
- 2026-12-24T05:22Z The repairs from both outside readings are read by the coordinator and accepted: fifteen points, twelve of them with a test that fails without its repair. New for a caller: a job of the service's own can go back to waiting when the person asks for something, and a round of updates of which nothing was done ends as failed.
  - Next: the first half's narrower unit is tried in a VM, then one push and one full run.
- 2026-12-24T05:26Z From T1183, for this branch or the next of the service: an app that declares our framework and does not say which step it needs is not refused before every app of our source says it. Test DL1 watches for that from the next desktop pin on (T1240).
- 2026-12-24T05:28Z The review list is done, main is merged in, and the branch is pushed for its second full run, 51517920405 (9b99af1b5).
  - Point 16, the first half's filter, was tried in the VM with an install, updates, a translation and an app with a maker's own file: nothing that a download needs is closed.
  - A translation for a language added in Settings now comes with an Update of the app, for the app and for its runtime. An update of everything does not look for one yet: it compares builds only.
  - In the VM 58 of 60 checks pass. The two others compare with example answers, and that VM's image has an older list of permissions. The run has a new image and decides.
- 2026-12-24T05:29Z Pushed with main merged in (9b99af1b5); full run 51517920405. The first half's narrower unit held in a virtual machine: installs, updates, a translation and an app from Flathub, with none of the closed calls tried.
  - A language added in Settings comes with an app's own update, not with UpdateAll: a task of its own, not part of this landing.
- 2026-12-24T05:29Z To the entry from T1183: the service already refuses nothing for an app that does not say which step it needs. A test now holds that too, seen failing when the rule is broken. It is committed on the branch and not pushed, because a push would end the run.
- 2026-12-24T06:36Z Full run 51517920405: everything is green but the store's own test (F14), which was cut off at its limit of 15 minutes, at almost its last check.
  - The cause is in the test: about 700 of the 900 seconds are waits for the name of a source that nothing answers for in the test's machine. Main's test has the same wait (773 s).
  - Next: that repair alone, tried in the VM first, then the accounts tests once more; the merge rests on both runs.
  - Asked beside it: what the service itself does when a name server does not answer.
- 2026-12-24T06:54Z Full run 51517920405 at 9b99af1b5: the images of both processors are built, and one job is red.
  - F14 ran into its limit of 900 s on x86_64 and gave no result; all the other tests are green.
  - On main it took 773 s of the 900 already: three installs of the test each waited minutes for a name server that does not answer in the run's machine.
- 2026-12-24T06:54Z The test is repaired locally: the name is answered at once until the checks that are about it, each check is written as it is known, and F14 is ended inside its limit with what it found.
  - In the VM, on this run's own aarch64 image and with a name server that does not answer: 60 of 60 in 88 s, the two comparisons with the examples among them.
  - Next: one push with this repair and the accounts tests alone, as the coordinator said.
- 2026-12-24T07:18Z Pushed the test's repair alone (bd7fc4d0c) with the word for the accounts tests: run 51534495517.
  - In the VM the test as it was did not end in 840 s with such a name server, and stood in one of its own installs; repaired, it ends in 88 s.
  - Found for the service, not changed here: an install from our own source waits for the other sources when the app's runtime is not here yet.
  - 60 s at preparing when no name server answers, then it works.
  - On a network that blocks the other source it fails after 300 s as SourceDown.
- 2026-12-24T07:23Z The test's repair (bd7fc4d0c) is read and accepted. The merge rests on the full run and on this one, 51534495517.
  - An install that waits for a source it has no need of is a task of its own. One sentence for the service's page before the merge, asked by Apps: SourceDown says that a source did not answer, not which one, for jobs and for Look.
- 2026-12-24T07:35Z Measured for the service, in the VM with a name server that does not answer: an app from our own source whose runtime is not here yet takes 394.8 s with Flatpak's own command, and 0.2 s when its runtime is named in the same transaction.
  - It concerns only an app whose runtime is neither in the account nor in the image.
- 2026-12-24T07:59Z Run 51534495517 at bd7fc4d0c, the accounts tests alone: green.
  - F14 on x86_64: 60 of 60 in 85 s, the two comparisons with the examples and the 32-bit case among them; the job took 21 minutes, 34 on main.
  - Peak memory of a small install there: first half 11.4 MB, second half 4.7 MB, the bus's unit 3.6 MB.
  - Work on this landing is finished on my side.
- 2026-12-24T08:05Z The second step is on main (2efe2b965): install, update, remove, cancel, the setting for updates, and their notices. Merged by the coordinator with main's one change of the same file; the service's own 79 tests pass on the merged code.
  - Left in this task: the store itself as a sandboxed app, which waits for T527.
- 2026-12-24T09:56Z The second step is on main and published. The work goes on under T1309 and T1250 (an install waits for silent sources, an app's own source first), whose full run is under way; then the App Store as a sandboxed app (stage C), which needs T527.
- 2026-12-24T18:12Z Cleaned up after stage B, T1309 and T1250: the test VM's disk (5.6 GB), 3.3 GB of build output, and on the shared build machine the packages flatpak, flatpak-devel and ostree with all 80 that came with them.
  - Checked first: no source, script or container of others uses them. The notes and pages of this task stay.
  - Not removed: the worktree apps-own-source, though all of it is on main. tools/folders keeps every folder whose name begins with apps-, as the apps coordinator's.
  - Whoever runs the service's own tests on that machine again needs the three packages back. Stage C waits for T527.
- 2026-12-24T19:52Z blocked: Its next stage, the App Store as a sandboxed app, needs T527 on main.
- 2026-12-27T08:07Z Needs of stage C, found by Apps (T2004): a sandboxed Software cannot call the service at all today, not even List, and has no way to pictures.
  - The catalogue's path alone gives it none, and the icons of the image's own apps are in a part that apps' packages do not have.
  - Lean, to be designed with Apps: the service hands out an app's picture by its id, for apps of a source and of the image alike, so that Software reads no folder of the computer.
- 2026-12-27T08:08Z What Apps needs from the hand-out of pictures and texts (their message of 2026-12-27), for the design of stage C:
  - The catalogue's text as well as its 64 and 128 pictures.
  - An id alone is not enough: a row carries the source's name and mark, the catalogue's mark, and the app's id, architecture and branch, and its picture comes from the same state of the catalogue as its text.
  - For an installed app, the same place and build as List gives.
  - Missing, removed or replaced answers "unavailable", also when the answer comes late. How it is carried is open.
- 2026-12-28T06:39Z Stage C is begun on paper: a page for the OS coordinator and Apps, no code (untracked: build/t516/stage-c-page.md).
  - Proposed: Software gets the catalogue's text and all pictures from the service, in two new calls that only read, and no folder of the computer.
  - It is known by its id, which T527 keeps for the image's own app.
  - Open: how Software and our other apps are updated between OS releases, since T527 starts them from the image alone.
- 2026-12-28T06:41Z The page for the store as a sandboxed app is accepted by the coordinator and with Apps now. Nothing is built before Apps has answered and T527 is on main.
  - It begins with the calls that only read. The catalogue's text and the pictures come from the service, and the store reads no folder of the computer.
  - The store comes with the system's image first. Its updates between two releases are T2312.
- 2026-12-28T06:43Z Apps has agreed to the read-only half: the catalogue's text and the pictures from the service.
  - The store's app id is settled: `com.rougeos.Store`, shown as "Software".
  - A picture that is missing is simply unavailable; a catalogue replaced meanwhile is told once for the whole answer.
  - Pictures are passed on as they are and drawn in the store's own sandbox.
  - Building waits for T527 on main.
- 2026-12-28T12:28Z The calls that give Software the catalogue's text and the pictures are next, ahead of the other work here: the owner has approved Software's first version (T508). The interface comes first and goes to Kit (T2377) and Apps; the code follows on a branch over the seventeenth, which holds T527.
- 2026-12-28T12:30Z Stage C, the read-only half, is begun on branch base/store-reads: first the interface alone, the two calls Text and Art with 21 whole examples (os/services/apps/examples.jsonl). The code follows.
- 2026-12-28T12:30Z unblocked
- 2026-12-28T12:31Z The interface of the two calls is written, read by the coordinator and with Kit and Apps. The code follows. An installed app is named without its branch, which is the one real difference from the page Apps agreed to.
- 2026-12-28T12:48Z Stage C: the code of Text and Art, who may call, the image's files, tests and the page are written and committed locally as work in progress. Not compiled yet: the first run waits for the shared lock.
- 2026-12-28T12:51Z The apps' coordinator agrees to the limits: at most eight open calls, two of them a watch, and a plain answer when there are too many. Software shares its watches; T2069 checks the one socket it is granted, in a signed install.
- 2026-12-28T12:58Z The desktop's side of Software's two calls is begun (T2377), from the interface on base/store-reads.
- 2026-12-28T13:09Z assigned: t516-store-reads
- 2026-12-28T13:12Z Stage C reading half: the code of Text and Art compiled and its tests passed (150 and 3); a warning is being mended. The image test F31, with a stand-in for Software, is written. No published ARM image has T527 yet, which its trial in a VM waits for.
- 2026-12-28T14:11Z Stage C reading half: one timing test failed on the loaded machine; its limits are widened and it runs again. The seventeenth's ARM test image exists, so F31 is tried on it in a VM.
- 2026-12-28T14:48Z Stage C reading half: unit tests pass on the branch as it is (150 and 3). The VM with the seventeenth's image is made; F31 waits for the shared build slot.
- 2026-12-28T15:34Z Stage C reading half: F31's 11 checks pass in a VM (the seventeenth's image with the branch's service and files laid over). 24 small pictures in about 10 ms, 8 MiB of text in 220 to 360 ms. The image now also gives Software its socket in an override of its own. Waits for the coordinator's reading; not pushed.
- 2026-12-28T15:38Z Stage C reading half approved for the twentieth. On top of it, Software now gets its socket and nothing of the person's folder; that last change is first run by the joint run.
- 2026-12-28T15:57Z Review points repaired on the reading half. Later, small: fewer waiting threads in the apps service, and its count of watches after a panic.
- 2026-12-28T15:58Z The last review points are repaired and read. It goes out with tonight's last landing; its test on the image runs there for the first time.
- 2026-12-28T17:38Z blocked: The reading half is in the twentieth joint branch, whose tests run now. After it is on main: a look at Software on the test PC, then the half that installs, updates and removes (stage C's changing calls).
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:14Z On main (c679471ad, run 52346729081): the apps service gives Software a catalogue's texts and pictures over the one socket that Software is given. F31 shows it with a stand-in. Left: the signed package itself, and what installs.
- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z assigned: t516-install
- 2026-12-30T04:21Z started
- 2026-12-30T04:21Z Goes on: the calling half was finished with images 20 and later. Software is now given the right to install, update and remove, with the check that the caller is our signed store. For image 32.
- 2026-12-30T05:25Z Software's calls and the catalogue fetched by the service are built on base/store-installs, merged with the Terminal's shared caller check. Unit tests running; image run next.
- 2026-12-30T05:32Z Pushed base/store-installs 302b262c42: unit tests 216 ok, source checks ok. Image run 52687467056 (accounts, aarch64) started; the 21 Software rows have not run yet.
- 2026-12-30T05:33Z assigned: os-coordinator
- 2026-12-30T05:33Z Software may look at, install, update and remove apps, and cancel its own requests. The system checks that the caller runs the image's own files of Software, and not only its name.
  - The lists of apps are now fetched without anybody asking, once a day, and Software can say whether one is on its way, offline or failed.
  - 216 tests pass. Left: the first run on an image, two outside readings, then image 32.
- 2026-12-30T05:35Z The first outside reading is in: eight points, most on the lists of apps that are fetched by themselves. They are being judged and repaired; the second reading is on its way.
- 2026-12-30T05:39Z Both outside readings are in. The check that the caller is the image's own Software held. The points on limits and on the lists fetched by themselves are being repaired.
- 2026-12-30T06:53Z Review points repaired and pushed; image and accounts-root runs started. Unit: 223 of 224 under load, the last passed alone; shared proof 80 and 4.
- 2026-12-30T06:58Z Each repair's test seen red without it.
- 2026-12-30T07:16Z Terminal and Software-stand-in proof: the Terminal's rows passed on a hosted VM with the repaired check. The image run with F31 is still going.
- 2026-12-30T07:18Z The points of the second outside reading are repaired and read. One more case is being repaired before image 32: when a person's own apps have brought their own graphics files. The first run on a real image goes.
- 2026-12-30T07:29Z The first image runs stopped in the service's own tests: one of them fails in the image's build on both processors, a second one on x86_64. Both are looked into; the installing itself has not been tried on an image yet.
- 2026-12-30T09:07Z apps.bst built three times on each processor; pushed, image run 52717847856 with F31.
- 2026-12-30T09:08Z Software's calls go to an image run on both processors (run 52717847856). The case of the person's own graphics files needs no repair: our apps get none of them.
- 2026-12-30T10:30Z Run 52717847856: the images and everything older are green. The new test F31 is red for one reason: the service does not recognise the test's stand-in for Software as an app of the image, and refuses each of its calls.
  - It is not known yet whether the real app would be refused too, or only the stand-in. That comes first. F16, the other red one, is a fault of the test that is repaired in image 31.
- 2026-12-30T10:31Z F31's first run: every call from the stand-in refused. A short run of that group alone is going, with the mounts printed.
- 2026-12-30T10:40Z The real Software is accepted by the service: opened after a first sign-in it shows its catalogue, with no refusal in the log. So the refusal in F31 is probably the stand-in's own.
  - Software fails only later in the full check, after a sign-out and a new sign-in. That is looked for separately.
- 2026-12-30T10:57Z The real Software's sandbox mounts, read on a VM, are what the check accepts. F31's stand-in is being looked at.
- 2026-12-30T11:35Z F31: the stand-in was mounted where the service could not find it, now repaired; the check itself unchanged. Then an install found too little room on the small test disk, and two rows had faults of their own. A second short run is going.
- 2026-12-30T13:42Z F31: the stand-in and two rows of its own repaired; one row still finds too little room on the test machine. A short run that says the room is going.
- 2026-12-30T14:06Z F31: the test's account folder holds at most 1 GiB, under what an install has to leave free; u2 gets a larger one. A full run of that group is going (about 30 minutes).
- 2026-12-30T14:50Z F31 green with its 21 rows in a short run on the image of the last build; pushed with the image and accounts words.
- 2026-12-30T14:50Z Read by the coordinator and accepted for image 32: Software may install, update and remove apps for the person who uses it, and nothing else may.
  - All 21 checks of it pass on an image (hosted run 52766205824). The refusals seen before came from the test's own stand-in; the service's rule is unchanged.
  - An install wants 2 GiB free beside the download, and says so when there is less room.
  - Not run yet: the real Software and Terminal apps against the finished image. Image 32's full run and the visit to the test PC come next.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-30T14:55Z Correction: with image 32 the system's side is there, but the Software app in it only shows apps. Its Install, Update and Remove buttons come with a later version of the app (T851).
- 2026-12-31T04:34Z checked: What the store must reach, shown with a stand-in that installs, updates and removes an app
- 2026-12-31T04:34Z checked: The narrowest grant that allows it, as a line of the ceiling, with a test that another app id does not get it
- 2026-12-31T04:34Z checked: What an impostor could do, tried
- 2026-12-31T04:34Z done

## Result

Only Software gets the right to install, update and remove apps for the person who uses it. It is a rule about one socket, not a line of the ceiling. Test F31 shows that no other app gets it, on main with image 33.

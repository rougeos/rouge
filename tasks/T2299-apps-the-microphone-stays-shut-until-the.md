---
id: T2299
title: Apps: the microphone stays shut until the person says yes to that app
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T10:50Z
parent: T1733
---

## Goal

An app hears nothing from a microphone until the person has said yes to that app, and playing sound never needs a question.

How a package says that it records is decided (D450). This is what keeps the microphone shut.

The rule goes where the system already connects each app's sound to a device: the sound server's own connecting part (WirePlumber), which is made to hold such rules. The sound server itself is not patched. The rule knows the app from its sandbox, never from what the app says about itself, and reads the person's answer from the service that keeps them (T1733).

A package stays an ordinary Flatpak: it records in the usual way and calls nothing of ours.

First a trial, since two things are only read and not tried: what well-known apps do while their recording waits for an answer, and how the rule learns that an app wants to record.

## Done when

- [x] Without a yes, an app sees no microphone, gets no sound from one, and cannot record what other apps play; playing goes on as before. Shown by an image test that is red without the rule.
- [x] A yes counts at once, without a restart of the app, and so does taking it back. An answer that cannot be read is a no.
- [x] Tried with four apps that record (a browser, a recorder, a voice chat, a video call): what each does while it waits, after a no and after a yes.
- [x] A package with our section installs, starts and records with an unchanged Flatpak on another Linux.
- [x] The menu bar's sign can read from the same place which app records now (T110, Kit). Its form is agreed with Kit.
- [x] Read by both outside readers before it merges.

## Log

- 2026-12-28T05:54Z started
- 2026-12-28T05:57Z Apps wants to know the first image whose Access gives microphone and camera in `asks`, to try an app that records beside one that only plays.
- 2026-12-28T05:58Z The trial has begun, on the build machine (Fedora 44, PipeWire 1.6.12, WirePlumber 0.5.19, an unchanged Flatpak 1.18.6), in a runtime folder of its own, with made-up microphones that give a tone.
  - Read so far in PipeWire 1.6.11 and WirePlumber 0.5.19:
  - The sound server writes the app's id from its sandbox on each connection, and WirePlumber can hide a device from one connection; PipeWire then refuses the link.
  - Hiding the microphones alone is not enough: an app that asks for the usual source is then given what the speakers play. So the rule has to refuse that too.
  - An app that lists the microphones first and finds none may never try to record, so nothing would ask the person. That is what the trial with real apps has to show.
- 2026-12-28T06:40Z Seen so far, with real apps from the store and made-up microphones.
  - What holds: without a yes no tone of a microphone, of the speakers or of another program reaches an app, by the usual source, by name or by the speakers' monitor. Playing goes on. A yes gives sound after 20 to 50 ms and a no takes it within about 60 ms, without a restart of the app.
  - What does not hold: "the app sees no microphone" while there is no answer yet. A page in Chromium then says "no microphone found" without ever trying to record, so nothing can ask the person. The GNOME recorder shows a running recording and writes an empty file, also after the yes.
  - What works: one stand-in called "Microphone" that gives silence until the answer. Chromium, Firefox and the recorder then go on by themselves with the yes.
  - Still to look at: Mumble, Audacity and a video call app while waiting, the reading of the answers, and a package with our section on another Linux.
- 2026-12-28T07:00Z Settled with Kit for the section's texts, and written into D450:
  - Languages are spelled `pt_BR`, `zh_CN`; the line with no language is English.
  - A reason is one line of at most 120 characters. One that is longer is passed over, never cut.
- 2026-12-28T07:00Z Kit's side, for the page: an app of our framework declares `"kit": { "permissions": { "microphone": { "reason": "To record voice messages" } } }`.
  - The translations stand in the app's own catalogs, and the packing step writes the section from them (T2304).
  - The section's name has a hyphen: `[X-Rouge-Permissions]`.
- 2026-12-28T07:05Z The trial is through: six apps from the store, both versions of the sound server (1.6.11 of our base, 1.6.12), Fedora's unchanged Flatpak.
  - With a stand-in that is silent until the answer, Chromium, Firefox, the GNOME recorder, Audacity, Mumble and Jami all record at the yes, without a restart. With no microphone shown, only a recording started anew after the yes works, and Mumble, Jami and the recorder stay without sound.
  - After a no the sound stops within 60 ms and the app sees no microphone. It then behaves as on a computer that has none.
  - Mumble alone does not come back after a no and a second yes: it has to be started again.
  - Correction: an earlier reading said that Mumble stays silent after the yes. That was my measurement (its voice detection dropped the steady tone), not the app.
  - The answers are read by a small plugin over com.rougeos.Answers. Eight kinds of failure and a missing socket: the app gets no sound until they can be read again, then by itself.
  - A package with our section builds, installs, updates, runs and records on Fedora.
  - Audacity tries the microphone six times at its start, 3 to 10 ms each: the question should come only for a recording that stays open, about 300 ms.
  - Not tried: the real rouge-answers behind the rule, real microphones, a real call in Jami. The first two belong to the image test.
- 2026-12-28T07:05Z Two corrections to the entry above.
  - After a no and a second yes, Mumble has to be started again, and in Chromium and Firefox the page has to ask for the microphone again: its recording ended at the no. The recorder, Audacity and Jami go on by themselves.
  - The package on Fedora: it records there without our rule. With our rule beside the same package it gives silence, and sound after a yes.
- 2026-12-28T07:05Z The proposal is with the coordinator: the rule, how it reads the answers, the question, and the form for the menu bar's sign. Nothing is built into the image before the word on it.
- 2026-12-28T07:06Z Accepted by the coordinator; the building begins on base/microphone, from the newest base/joint-17.
  - Built: the silent stand-in, the rule, the plugin that asks com.rougeos.Answers, the question for one word, and a sound socket of its own for sandboxed apps.
  - What the computer plays is not given to an app, also after a yes to the microphone.
  - The sign's list (Uses) waits for Kit's word on its form.
  - The sound server's next version comes first: an image for people may not have the rule before it. A check on the image goes red by itself.
- 2026-12-28T07:06Z The proposal is accepted by the coordinator, and the building begins.
  - It may go into the development and test images as soon as it is green. For an image for people the sound server's next version comes first, which arrives with T1693.
  - The form for the menu bar's sign is with Kit.
  - Whether a yes to the microphone also gives what the computer plays is with the lead coordinator. It is built as no.
- 2026-12-28T07:07Z Decided by the lead coordinator (D452): a yes to the microphone gives the microphone alone, never what the computer plays. That becomes a permission of its own later (T2320).
- 2026-12-28T07:14Z The form for the menu bar's sign is agreed with Kit: three states, one entry for each app and word.
  - An app that records and has its yes is told always, however short; the 300 ms count for the question alone.
  - An ended connection means "not known", never "nobody records".
- 2026-12-28T07:16Z Kit's word on the sign's list (Uses) is there, with five points on it; it is built with the rest. And D452: a yes to the microphone gives the microphone alone.
  - Every opening is told in order over one connection of the rule's that stays open. When it ends, the list is not known, and never 'nobody'.
- 2026-12-28T07:54Z The services are written: 5080a9d98 on base/microphone (local).
  - rouge-permissions has the question alone after 300 ms, `Tell` and `Uses`; rouge-apps has `Reasons` (D450); rouge-answers takes the word microphone.
  - Unit tests: 43 for rouge-permissions, 142 for rouge-apps and 30 for rouge-answers, all pass.
  - The rule, its plugin, the stand-in, the apps' own sound socket and Flatpak's patch 0010: 4e479e2c3, in no image yet. All rows of the lab pass with the sound server's next version. With today's one row differs, a new recording after a no is not told as refused; it hears nothing.
  - Kit's 16 example lines all hold with the changed interface. That test waits for Kit's file on main.
  - Next: image test G34, red without the rule and then green.
- 2026-12-28T07:56Z The interface is settled with Kit and read by the coordinator. The first image with it is next, with a test that takes the rule away at its end and must then fail.
- 2026-12-28T08:09Z The desktop's packer writes an app's reasons into its package since its fifty-third version (T2304, 4646f0429): the first real packages for the reader of the reasons. The reader takes the deployed file, not the printed form.
- 2026-12-28T08:10Z Pushed: base/microphone, with the rule in the TEST image and joint-17 merged in. A run for the image and the group graphics alone.
  - Image test G34 is written: a made-up microphone with a tone, and what the apps recorded is compared with it. At its end the same machine runs without the rule, and there both apps must hear the tone.
  - Its code ran on the build machine first, with the real rouge-permissions: 19 of 19 with the sound server's next version. With today's all but the one that is known (not told as refused after a no), which the image test does not judge there.
  - A product image with the rule and an older sound server is refused (os/tools/product-absent), and os/docs/upstream.md says so to whoever moves the pin (T1693).
- 2026-12-28T08:49Z Waiting for the image of run 52254053635 since 08:10 UTC. The framework's build tools were built anew in it, 25 minutes, and the tests start after the image.
  - Meanwhile, from reading my own change: the rule's plugin could leave out a message that was too long before the connection stood. It now ends the call, which the sign takes for 'not known'. Tried alone and with all rows of the lab; the commit is local and goes with the next push.
- 2026-12-28T09:45Z Run 52254053635 of 5f67cdd83: the image builds with the rule, G24 and G32 pass, G34 and G3 are red.
  - G34 stopped in its own set-up, so it says nothing of the rule yet: it started apps without the person's own Flatpak folder, which only their manager names. Repaired in the test.
  - G3 is red in T2292's three lines. They ask for the tests' app by the name it had before T527; each branch was green alone, and joint-17 and joint-18 both hold the old name. The one word is repaired in a commit of its own on base/microphone.
  - Next: G3's machine again on the same finished image, by hand, with no second image.
- 2026-12-28T09:47Z Correction to the entry before: joint-18 is not red in G3. It has not T527's new names yet, so the old name is the right one there.
  - Only joint-17 holds the new names with the one old word, and joint-18 gets it when joint-17 is merged in. The commit on base/microphone repairs it.
- 2026-12-28T10:18Z On the finished image, run 52269543072: G3, G5, G24, G31 and G32 are green, and G34 has 17 of its 19 rows green, with the real answers' service.
  - Shown there: silence without an answer, the question with the app's reason, the tone 83 ms after the yes, the last tone 2 ms after a no is kept. Without the rule both apps hear the tone, so the test can fail. G34 took 46 s.
  - Red, a row of the test: it waited for the answers' service to be starting, and nothing had called it. The test has to call it.
  - Red, a small fault of the rule: a program outside a sandbox sees the silent stand-in for some milliseconds after it connects. In the lab 43 % of single listings showed it. The real microphones were never seen through the apps' socket, in 142 tries.
  - A setting that lets those programs wait for the session manager's word hides it from the first moment. I am measuring what it costs.
- 2026-12-28T10:42Z Going on after a pause (usage limit). In work: G34's two red rows. Both repairs are written and not committed yet; the lab is being read, then G34's group runs again on the finished image.
- 2026-12-28T10:54Z Both red rows of G34 are repaired, joint-17 is merged in, and 7906480f0 is pushed with G3's machine as its only test: run 52279937034.
  - The stand-in: programs on the usual sound socket now wait until the session manager looked at them, about 5 ms. In the lab none of 142 listings showed it, before that 58 of 142.
  - The test calls the answers' service itself, so that it is starting and silent while the row is judged.
  - This changes a file of the image, so the finished image could not show it and a new one is built.
  - The lab with the played answers: 19 of 19 with the sound server's next version; with today's, only the known row on 'refused'.
- 2026-12-28T10:54Z Correction to the entry before: without the repair 60 of 142 listings showed the stand-in, not 58.
- 2026-12-28T11:19Z All of it is written, and the image test passed 17 of its 19 rows on the finished image; both others are repaired, and a run tests them. The outside readings have begun.
- 2026-12-28T11:22Z Both outside readings are in and judged by the coordinator. I read them now and make the repairs in one go: the rule, its plugin, the two services, the tests and the pages.
  - Run 52279937034 may finish on the commit before; it is read for what it still says. No push before the coordinator has seen the diff.
- 2026-12-28T11:42Z The green run 52279937034 is read: G3, G5, G24, G31, G32 and G34 pass on the commit that the outside readers read.
  - The repairs are being written. In the lab: the rule now also holds the links themselves, all recordings of a program are told as one, and the questions' service passes its 48 unit tests.
  - Kit's own test needs its few lines for the reasons in the same push: they are written, as a commit of their own.
- 2026-12-28T12:09Z The apps' service passes its tests with `reasons` inside `About` (142 of 142).
  - The rule is being tried in the lab: silence for what the computer plays now comes from a second silent source that the sound server never lists.
- 2026-12-28T12:47Z Stopped for a restart of the session. All 21 review points are written and committed on the work branch, not pushed.
  - In the lab the rule holds: a recording that asks not to be moved follows a yes and a no, and a link made by hand is refused or taken down.
  - Open: an app that asks for what the computer plays gets nothing where it should get silence.
  - Not run yet with the last state: the image test, the plugin's limits, the older sound server, real apps.
- 2026-12-28T12:57Z started
- 2026-12-28T12:57Z Going on in a new session. First the one open point: an app that asks for what the computer plays gets nothing where it should get silence.
- 2026-12-28T13:09Z assigned: t2299-microphone
- 2026-12-28T13:15Z Cause of the open point found by reading, a run is to confirm it: the sound server's reply to a new recording names its source, and it knows no source of the class that the second silent one has. The reply then has no name.
  - Waiting since 05:02 for the build machine: the Mac is short of memory (12.6 of 13.3 GB swap), and even 'uptime' takes minutes there.
- 2026-12-28T13:49Z Waiting for the slot for short jobs: my first runs are the tenth in the queue at 05:49, after a run at 05:36 whose starter had given up on the busy machine.
  - Meanwhile: a version of the rule without the second silent source is written, to be compared with real apps (Firefox, Chromium, the GNOME recorder, Mumble).
- 2026-12-28T13:56Z The open point's cause is found, and shown by the smallest case.
  - The sound server answers a new recording only once it is linked to something that it also lists as a source or a speaker. The second silent source was made so that it is never listed, so the answer never came: the app's recording hung, with no error.
  - So a silent source that no app sees cannot work. Two ways are compared with real apps now: the app gets the usual error 'no such source', or a source that is listed.
  - Seen on the way: Firefox lost its own playing through the hanging recording. That state does not go into an image.
- 2026-12-28T14:14Z The open point is closed: an app that asks for what the computer plays hears silence, with every answer, also when the answer changes meanwhile. All rows of the lab's set on links hold with the sound server's next version.
  - Why not simply an error: Firefox opens one stream for both ways, and with an error the page lost its own playing. After a no that is an ordinary case: what the speakers play is then the only source it lists.
  - Why not a source that every app sees: after a no, Chromium took it for a microphone and reported a fault.
  - So the silent source is shown only to the connection that asked for what is played. Mumble with its echo cancelling was fine in every form.
  - Next: the rest of the set, the older sound server, real apps, the image test, the services' tests.
- 2026-12-28T14:37Z On the sound server's next version all of the lab's sets that have run are green: links, the main set, what happens when a service fails, and one device that plays and records.
  - The questions' service passes its 48 tests and rouge-answers its 30. In the queue: today's sound server, real apps, the image test's own code, the apps' service.
- 2026-12-28T15:38Z The rule and its test are ready to be read; nothing is pushed.
  - Real apps found a fault in my own repairs: Firefox ended its recording at the yes, because the silent microphone went from its list. Now a connection that had it keeps it with the yes, and loses it with a no. A new connection never sees it.
  - Firefox and the GNOME recorder then go on in the same recording, as Chromium and Mumble did before.
  - The test is G39 now (G34 is taken). Two new rows hold that case; each was red with a rule made wrong on purpose.
  - The rule needs the desktop's dialog, which listens only where the image asks at a first start. So that switch goes in first (T1733). G39 is red on an image without it.
  - On the way: the integrity script still wanted 19 rows of this test, which has 31. It would have been red in the image, whatever the rule did.
- 2026-12-28T15:56Z The final state is checked, and the coordinator has the range to read.
  - On the sound server's next version and on today's: all 31 rows of G39's own code in the lab, and the sets for failures and for one device that plays and records.
  - rouge-apps: 142 tests pass. check-sources: 36 passed, 0 failed, 3 need Linux.
  - Not run yet: G39 in an image. That is the full run after the first-start switch is on main.
- 2026-12-28T15:57Z The three commits are read whole and approved. One outside reading of the rule and its small plugin is being prepared; then one full run, once the first-start question is switched on.
- 2026-12-28T16:03Z The text for one more outside reading of the rule and its plugin is ready; the coordinator starts it.
  - The page now also says what has to stay true of the sound server.
  - check-sources on the newest commit: 36 passed, 0 failed, 3 need Linux.
- 2026-12-28T16:17Z A second outside reading is in, its points are being repaired.
- 2026-12-28T17:59Z The points of the second outside reading are being repaired: of ten, nine are repaired, each with a test, and one is a sentence in the page. The last trials on the build machine are running.
- 2026-12-28T18:46Z The review points are repaired and the change is read. The joint branch with tonight's test repairs is merged into the work branch, on the machine only; check-sources: 37 passed, 0 failed. The last trials run before the test in the image.
- 2026-12-28T19:38Z The last trials on the build machine have passed on the merged version, with both versions of the sound server. G39's 36 rows are green there. What is left is the test in the image, which waits for its turn tonight.
- 2026-12-28T19:39Z Review points repaired. The branch is pushed (ef48b8e9f), and its image run is under way.
- 2026-12-28T20:50Z The test in the image: 35 of 36 rows of G39 are right. The last one waits for the switch that asks, which this image did not have yet.
  - The order: this comes after the switch that asks. It goes into the twenty-third joint branch, which stands on the twenty-second.
- 2026-12-28T21:35Z The branch with the switch that asks is pushed (7dedc92c0a). Its image run is 52390424912, with G39 beside the desktop's own dialog for the first time.
- 2026-12-28T23:15Z Waiting for the branch's image run (52390424912), whose image compiles the desktop's framework from the start, about an hour and a half.
  - Then its test of the microphone (G39) runs, and the next commit, which is read and approved, is pushed.
- 2026-12-28T23:29Z checked: Without a yes, an app sees no microphone, gets no sound from one, and cannot record what other apps play; playing goes on as before. Shown by an image test that is red without the rule.
- 2026-12-28T23:29Z checked: A yes counts at once, without a restart of the app, and so does taking it back. An answer that cannot be read is a no.
- 2026-12-28T23:29Z checked: A package with our section installs, starts and records with an unchanged Flatpak on another Linux.
- 2026-12-28T23:29Z checked: The menu bar's sign can read from the same place which app records now (T110, Kit). Its form is agreed with Kit.
- 2026-12-28T23:29Z checked: Read by both outside readers before it merges.
- 2026-12-28T23:29Z Image run 52390424912 is green, G39 all 36 rows, G24 green. Read row by row; the boxes it shows are ticked (the package on another Linux by the 07:05 trial).
  - The image has sound server 1.6.11, so 'told as refused' after a new recording is not judged, and after a no such a recording hears silence, not nothing.
  - Correction to 21:35: the report does not show that the desktop's own dialog was connected during G39; its answers came from the test's part.
  - Two rows lean on something they do not check: that the made-up microphone is really gone in 'no microphone', and that the second app's list can be read where it must be empty. G24's 'the app records' now counts silent bytes. Test repairs, not faults of the rule.
- 2026-12-28T23:29Z Still open.
  - Box 3: a real video call was not tried (six apps were: two browsers, two recorders, two voice chats).
  - On the test PC: a real app and a real microphone with the desktop's dialog on screen, yes, no, after a lock, and playing unaffected.
  - Kit: the sign for who records (T110) and the switch in Settings.
  - Next versions: sound server 1.6.12 before any product image; what the computer plays as its own permission (T2320).
- 2026-12-28T23:46Z The test repairs are committed (dab68c47c9, local): G39 shows that the microphone is gone and that the second app saw a source before its no; G24 gives its app a yes and checks for the source's sound. Lab: 36 of 36 rows with both sound servers; each new condition seen red. G24 itself has not run in a machine yet. The desktop's real dialog getting the question is left for the test PC.
- 2026-12-29T00:08Z On an image (run 52411718460) an app gets nothing from the microphone until the person said yes to it (G39 green). One older sound check is red by its own fault, a tool that the test app does not have, and is being repaired.
- 2026-12-29T00:12Z In an image: G39 passes. G24 was red by the test itself (the test app has no tr); the recording is now counted outside the app. Red with silence and green with the sound in the lab, not yet run in a machine.
- 2026-12-29T00:35Z Not ready for the twenty-third yet: in the older sound check (G24) the app has the person's yes and still records silence. The check of the microphone itself (G39) is green in the same run.
  - Being looked into: whether the test's own source makes no sound there, or the yes comes too late for an app's very first recording.
- 2026-12-29T00:39Z G24 in an image: with the yes the app still recorded silence, cause not yet found. The row now records what the app's stream is linked to and whether the same source sounds outside the app; green in the lab. Next: one more run of G3.
- 2026-12-29T00:46Z Seen again on the build machine with the real service that keeps a person's answers: right after a person's very first yes, the app still records silence. The cause is being looked for.
  - So the microphone waits for the twenty-fourth joint branch, unless it is repaired before the next full run starts.
- 2026-12-29T00:50Z Correction to the entry before: what was seen on the build machine was a fault of the test set-up there, not of the rule. With it repaired, an app hears the sound at once after a person's first yes, with the real service too.
  - So the silence on the image has no known cause yet. The run that shows what the app's recording is connected to is under way.
- 2026-12-29T01:03Z The run on the image says where it is: after a person's very first yes the rule did not hear of it, and the app's recording stayed on the silent microphone. All of the other microphone checks pass in the same run.
  - So the rule leaves the twenty-third joint branch and comes with the twenty-fourth. The cause is now looked for in a virtual machine with this same image.
- 2026-12-29T01:23Z G24's image run showed the yes not reaching the recording; cause still open. The answers are now also read again when an app without a yes begins to record (local, lab: red without it, green with it). Next: the same steps in a virtual machine here, which waits for a free slot.
- 2026-12-29T01:29Z A net is built and read: when an app without a yes begins to record, the answers are read once more, at most once a second. So a yes that was missed counts at the next recording.
  - The cause itself is still looked for, on hosted machines now, four variants of the test at once. The net stays out of those runs, since it would hide the fault.
- 2026-12-29T01:34Z Four trial branches for hosted runs are ready (local): the same test twice each, with more to see, to find why the yes did not arrive.
- 2026-12-29T01:52Z The fault is found, and it is the test's. An app's first start drops what was said about it before, on purpose: the old answer may have been about another app of that name. The test gave its yes before the app had ever started, which nobody can do: Settings has no switch for an app that has not asked.
  - Seen in the first of four trials on an image: the rule hears the yes within 4 ms. Three seconds later the app's first start sets it back to unanswered, and the app then records silence, as it should.
  - Left: the test in the right order, one whole green run of it, and a real video call.
  - The entry that said that a person's very first yes does not reach the rule is wrong with this.
- 2026-12-29T01:55Z Correction: the earlier entries saying that a person's first yes did not reach the rule on an image were wrong. It did. The sound check gave its yes before the app had ever been started, and a first start drops what was said before, as the answers' service says it does. The check now gives its yes after that start and also judges that an earlier one does not count. Not yet run on an image.
- 2026-12-29T02:15Z The corrected check is green on an image (part G3, run 52429073352), in the right order now: the app starts for the first time, records silence, and hears the microphone after the person's yes. A yes given before the first start does not count, and the check says so. All eight rows of that part pass. The microphone goes into the twenty-fourth joint branch.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T06:43Z On the twenty-fourth image the sound checks pass (G24, run 52449855772). The longer check G39 has one row to run again: the test listened before the sound had begun. That is repaired in the test.
- 2026-12-29T08:23Z The full run of the twenty-fourth image shows it: apps heard only silence until the yes. One comparison sound went to another output of the test machine; the test names its output now and runs again (run 52477525780).
- 2026-12-29T10:03Z In the twenty-fourth image, on main; main's run of it is building. Left: a real video call, tried by hand on the test PC once that run is green.
- 2026-12-29T10:50Z A real call on the test PC with image 24, between two ends on one page, with a made-up microphone that gives a tone.
  - Chromium: while the system's question stands, the call is up and carries silence. After Allow the tone is heard at the far end by itself, and the orange sign is in the menu bar.
  - Firefox, with the yes already given: the tone at once. After Don't Allow: silence, the page is told that the microphone has ended, the call stays up, and there is no sign.
  - A microphone that is connected after the yes is taken into the running call by itself. While the question stands the sound programs use under 2 % of one processor core.
- 2026-12-29T10:50Z checked: Tried with four apps that record (a browser, a recorder, a voice chat, a video call): what each does while it waits, after a no and after a yes.
- 2026-12-29T10:50Z done

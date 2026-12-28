---
id: T863
title: First run before any account: the base's half
status: in-progress
owner: t863-first-account
area: os
created: 2026-12-23
updated: 2026-12-27T16:15Z
blocked: On main: the first account and what the computer remembers. What is left is in T1757 (the setup starts by itself) and T1776 (the keyboard at the sign-in screen).
---

## Goal

What the base gives the first run of a new computer, before anybody has an account.

The owner wants onboarding to cover the broader first run (T497, as the apps coordinator relays it). The steps before the first account cannot be an app of a person: there is no person yet, and no folder to save answers in.

What is decided already (spec 04): the first run names the computer and creates the first account, which is an administrator, with its password and a recovery key that is shown once. Networks, devices and the name are the computer's, not a person's.

What is missing, read on our image on 2026-12-23:
- Nothing on the image does any of this. Accounts are made by a command, as root.
- A language, keyboard or time zone that is set today is forgotten at the next start, because that part of the system is made again each time.
- No program without rights may create the first account.

## Choice

May the computer itself remember its language, keyboard and time zone?

Today only the computer's name, its Wi-Fi networks and its Bluetooth devices belong to the computer. Everything else belongs to a person.

The first setup asks for a language, a keyboard and a time zone before anybody has an account, so they need a place.

If the computer remembers them:
- the sign-in screen speaks the right language and takes the right keys, before anyone is chosen;
- a second account starts from them;
- each person can still have their own language and keyboard, and theirs wins once they are chosen on the sign-in screen;
- there is one time zone for the computer, as on a Mac: it says where the computer is.

If it only holds them until the first account takes them:
- the list of what the computer remembers stays as short as today;
- with several accounts, the sign-in screen is in English until someone is chosen;
- each person has a time zone of their own, and programs that run for nobody use UTC.

The building starts the same way for both answers.

1. The computer remembers all three; a person's own language and keyboard win (Recommended)
2. Only until the first account takes them

## Answer

- 2026-12-26T08:46Z option 1: The computer remembers all three; a person's own language and keyboard win (Recommended)

## Done when

- [ ] A page agreed with the apps and desktop coordinators: the steps, which come before the account and which after, and who draws them
- [x] Where the answers from before the account are kept: each one in the place it belongs to, so that a restart in the middle asks only what is missing
- [x] The one narrow way in which the setup screen creates the first account, closed for good once one exists
- [ ] Language, keyboard and time zone that hold after a restart, for the computer and for each person

## Log

- 2026-12-23T14:24Z Coordinator: the apps and desktop coordinators have a proposal: the first account is the line. Before it: language, keyboard, network, time zone, the computer's name, the account itself, drawn by a program of the image. After it: everything that is the person's, in the Onboarding app. Decided of this is only the name and the first account (spec 04); the rest is proposed.
- 2026-12-23T14:26Z Coordinator: the owner is asked in T864 (area apps) where the line between setup and the signed-in desktop runs. The base's half follows that answer.
- 2026-12-23T14:44Z assigned: first-run agent
- 2026-12-23T14:44Z Coordinator: the design is started without waiting for T864: the page has to hold for both answers and say what differs.
- 2026-12-23T14:45Z started
- 2026-12-23T14:47Z Read: the state model, the account service and its code, the session and boot specs, the decisions on what the computer may keep.
- 2026-12-23T14:58Z Found, for the page: systemd's own language, keyboard, time-zone and name services can keep their files in a folder we name, so no service of ours is needed to store them.
  - Two traps: the language service answers en_US when nothing was chosen, and the time service answers UTC, so "missing" is told by the file and not by asking them.
  - The record's provisional mark is not the one for an unread recovery key: it means a folder taken back in, and the next sign-in clears it.
  - The image has no NetworkManager yet (T197), so today nothing on it can join a Wi-Fi network.
- 2026-12-23T15:01Z Tried on the image's own files, in a container: the computer's language, keyboard, time zone and name are kept by systemd's services in a folder of the machine area and are back after a new start.
  - Only the setup user could write them; another account was refused, and so was the setup user for anything else.
  - A person's own language, time zone and layout reach their session and their service manager from their account record, with no code beyond the record.
  - Not tried: a real start with the sealed image, and networks.
- 2026-12-23T15:02Z The design page is written and ready for the coordinator to read: each answer's place, resuming, the first account, the recovery key, the session, and seven stages.
  - One new question for the owner: may the computer itself remember language, keyboard and time zone, which the decided list of shared settings leaves out.
- 2026-12-23T15:03Z asked: May the computer itself remember its language, keyboard and time zone? Today only the computer's name, its Wi-Fi networks and its Bluetooth devices belong to the computer. Everything else belongs to a person. The first setup asks for a language, a keyboard and a time zone before anybody has an account, so they need a place. If the computer remembers them: - the sign-in screen speaks the right language and takes the right keys, before anyone is chosen; - a second account starts from them; - each person can still have their own language and keyboard, and theirs wins once they are chosen on the sign-in screen; - there is one time zone for the computer, as on a Mac: it says where the computer is. If it only holds them until the first account takes them: - the list of what the computer remembers stays as short as today; - with several accounts, the sign-in screen is in English until someone is chosen; - each person has a time zone of their own, and programs that run for nobody use UTC. The building starts the same way for both answers. (1: The computer remembers all three; a person's own language and keyboard win (Recommended); 2: Only until the first account takes them)
- 2026-12-23T15:03Z OS coordinator: the design page is read and accepted.
  - systemd's own services keep the computer's answers. We write no store of our own.
  - The setup screen runs as a user of its own, only on a computer that never had an account.
  - The first account exists only once the recovery key is confirmed. A power cut before that leaves nothing behind.
  - One question goes to the owner. The first stages are the same for both answers and start now.
- 2026-12-23T15:06Z The page is accepted. Begun: stage 1 (the folder, the drop-ins, the small step), on base/computer-answers.
- 2026-12-23T15:17Z Stage 1 is written: the folder, the three drop-ins, the small step, its unit tests (16, passing), the image test and the document.
  - The image already has every language: 326 with modern text, in 211 languages. A further one costs from almost nothing to 3 MB, so nothing has to be added for Settings or setup.
  - Waiting for the shared lock to try the real units in a container; no image build before that passes.
- 2026-12-23T15:24Z The container trial found two things no unit test could.
  - The watch on the folder never started: it was ordered in a loop with the step it starts. Fixed, being tried again.
  - systemd gives no error when it cannot keep a new keyboard. The document says so, and that the list of answered questions is what tells.
- 2026-12-23T15:30Z Waiting on the shared lock for short jobs: about 10 minutes for the first trial and 6 so far for the second, with four others in the queue. The trial itself takes under 2 minutes.
- 2026-12-23T15:40Z The second container trial passes. Four answers given in a burst are seen, listed and applied in 326 ms by one run; a single change in 332 ms.
  - Bad files (empty, a link, 200 MB) are moved aside and named. With no area, a new language, zone or name is refused.
  - Pushed to base/computer-answers for its first run: the TEST image and the test CA1 only.
- 2026-12-23T15:49Z For the size review: the image carries 24 MB of languages in old character sets (174 entries that are not UTF-8), which nothing of ours uses. Left as they are.
- 2026-12-23T16:30Z First run red (51371718409): the product, twice. CA1 (set, restart, read back) and CA3 (closed area) pass on the image.
  - An ordering loop: the watch on the folder was placed before the start's basic part, and the machine area after it. systemd breaks such a loop by dropping a job; in one start of six it dropped the machine area itself, and nobody could have signed in. Only on this branch. Fixed; systemd's own check finds the loop before and none after.
  - CA2: a power cut can leave the computer's name empty, because systemd's service does not write it through to the disk. Our step now keeps a good copy and puts it back.
- 2026-12-23T16:49Z Pushed the repair, with main merged; the run names CA1 only.
  - Tried first: 21 unit tests, 19 of 20 planted faults caught (the last one is covered by a second check), 55,000 runs against files that change meanwhile, and power cuts on a small disk: the name was lost in 2 of 40 before, in none of 40 after.
  - GitHub's shared budget of calls is spent, so the run's state is not known for now.
- 2026-12-23T16:49Z Looking first at the three TPM units that failed after the third power cut of the test: which error, and whether the TPM counts such cuts toward a lockout.
- 2026-12-23T16:51Z The three TPM units that failed after the third cut: the return code is not in the logs that were kept, so lockout is not confirmed.
  - It fits Q131 (b): systemd's own NvPCR indexes count one failure for each power cut. The test's software TPM allows 3 (spec 23, section 6.9), the lab PC's 32, and they failed after the third cut.
  - Our own keys are not touched by it: the machine ID and the machine area came from the TPM at that same start. No run for this.
- 2026-12-23T17:20Z CA1, CA2 and CA3 pass on the image (run 51386214536). The first power cut did empty the name, and the good copy put it back.
  - No ordering loop at any start. The same three TPM units failed after the third cut, as before.
  - Ready for the coordinator to read, then one full run.
- 2026-12-23T23:38Z Both outside readings of the first stage are done and judged against the code. The one that matters: a power cut in the middle of a recovery could delete the last good copy of an answer. It is repaired before the full run, which waits for the owner's answer.
- 2026-12-23T23:39Z The coordinator accepted stage 1 by reading. The full run waits for the owner's answer.
  - A first outside reading is done. Six small repairs follow from it, and four limits go into the document in a line each. A second reading is still to come.
  - The main repair: when the last good copy comes back, the file's name is never empty, so a second power cut at that moment cannot lose the copy too.
- 2026-12-24T00:09Z The repairs from both outside readings are in one commit, 32 unit tests with them.
  - The recovery is cut before each of its steps in turn, for three of the files and three kinds of bad file: the answer is there after every one.
  - 29 planted faults, the old recovery among them: all caught.
  - A new name against the recovery, 12,630 rounds: it arrived in the middle 803 times and always won.
  - With the real units in a container: bad files replaced, a killed run leaves no list, a folder that never holds still is looked at again every 5 s.
  - Not run on an image yet: that is the full run, after the owner's answer.
- 2026-12-24T00:09Z The coordinator read the repairs from both outside readings (08e632e1e, on the work branch, not pushed) and accepts them: a power cut during a recovery cannot lose the last good answer, a newer answer always wins, and a fault with one answer leaves the others in use. The full run on the image waits for the owner's answer to this task's question.
- 2026-12-24T05:03Z For the merge: its units need the line SystemCallFilter=~@aio (T1228), or the checker refuses them.
- 2026-12-26T08:46Z answered: option 1 (The computer remembers all three; a person's own language and keyboard win (Recommended))
- 2026-12-26T08:49Z The owner's answer is D421: the computer remembers all three, a person's own language and keyboard win, and there is one time zone, the computer's.
  - The first stage goes to its full run now. Both outside readings of it are done since 2026-12-23.
  - Then the first account itself (stages 3 to 5), as T864's answer has it: setup hands off at sign-in.
- 2026-12-26T08:53Z Stage 1 is on today's main and pushed for its full run: ddff1b111.
  - Its unit refuses the asynchronous system calls too, as every service now does (T1228). The check of the unit files passes.
  - 32 unit tests pass, and the trial with the real units in a container gives what it gave before.
  - The document says what the owner decided: one time zone, the computer's. The code never offered a person one of their own.
  - The image test says now that its three resets are power cuts, as the timing of every start asks (T1136).
- 2026-12-26T09:47Z The full run 51924475217 is read: all green but one group, and that one is this branch's fault.
  - MS1 and MS2 close the machine area, and it opened again: the service that reads the computer's answers asked for the area when its folder went away.
  - Reproduced in a container (five of five), repaired, and closed and opened again with nothing holding it.
  - Found on the way: systemd's three services held the area open when it was closed while they ran. They now end first.
  - Pushed (a7a0e83af); the new full run is 51929058946.
- 2026-12-26T10:13Z The full run 51929058946 is read: MS1 and MS2 pass on the image, and so do CA1 to CA3 and every restart time. One test is red, G7 in the group play.
  - In G7 the Tasks window opened, and Tasks ended before its first picture. The test does not keep Tasks' own words, so the reason is not known.
  - The run before passed G7 with the same desktop. Since then only the units that act when the machine area closes have changed, and G7 never closes it.
  - The failed job runs again (second attempt of the same run).
- 2026-12-26T10:15Z main is merged into the branch (its twenty-fifth desktop among it), and G7 now says why Tasks or the demo is missing: that app's journal, its core dumps, its service's result and exit status.
  - The reading is the one G8 has for Files, made one function for both; tried in a container with services that end in three ways.
  - Not pushed yet: main's own run has to finish its two images first, so that this branch does not build the same kernel and desktop again.
  - The change to spec 04 for the landing is remade on main's text of today.
- 2026-12-26T10:25Z The second attempt of the red job in run 51929058946 is green, G7 with it, so every job of that run has passed once.
  - Why Tasks ended in the first attempt is still not known: seen once in three G7 runs on this branch, all with the twenty-third desktop.
  - The run to land on is the next one, with main merged. It is pushed once main's own images are built.
- 2026-12-26T11:53Z Pushed (b9f75a64c, with main and its twenty-fifth desktop): the full run to land on is 51943733127.
- 2026-12-26T13:15Z Run 51943733127: every job that has ended is green, but one still runs: integrity boot.
  - It has stood in "Seal (sign) the images" since 12:56 UTC. The eight other parts of integrity needed 1.3 to 3.1 minutes for that step, and none of its tests has started.
  - Its limit is 90 minutes, so by itself it ends at about 14:24 UTC. Asked the coordinator whether to end it and run that job again.
- 2026-12-26T13:22Z The coordinator ends the hanging job and runs again what did not pass. The second attempt of 51943733127 is watched, one question every four minutes, with a word at once if the same step hangs again.
- 2026-12-26T13:35Z The landing run is green: 51943733127 on b9f75a64c, second attempt. 43 jobs passed, 6 skipped, none failed.
  - CA1, CA2 and CA3 pass, MS1 and MS2 too, G7 and G8 with the twenty-fifth desktop.
  - Of the 83 integrity results 79 pass; the other 4 are of the kind that only records a number.
  - The first attempt's one open job hung before its tests, while signing the images. The second needed 3.2 minutes for that step.
- 2026-12-26T13:37Z checked: Where the answers from before the account are kept: each one in the place it belongs to, so that a restart in the middle asks only what is missing
- 2026-12-26T13:37Z The first stage is landing on main: its full run is green (51943733127, 264 tests pass, none fail), and both outside readings were done on 2026-12-23.
  - Next: the page with the steps, agreed with the apps and the desktop, and the one narrow way in which the setup creates the first account.
- 2026-12-26T13:38Z checked: Where the answers from before the account are kept: each one in the place it belongs to, so that a restart in the middle asks only what is missing
- 2026-12-26T15:19Z OS coordinator: stages 3 and 4 begin, on the account service as it stands in the joint branch: the setup's own way to make the first account, with the recovery key shown before the account exists.
  - The page with the steps comes after it, with the apps and the desktop.
- 2026-12-26T15:22Z assigned: t863-first-account
- 2026-12-26T15:22Z started
- 2026-12-26T15:22Z Begun: the first account (stages 3 and 4), on base/first-account from base/joint-1. The design and the code of today are read.
- 2026-12-26T16:06Z The first account's way in works on the real service, on a private stand in the build machine; not yet on an image.
  - Unit tests: 239 pass (230 before). The two searches also run a creation that waits for its person: 1704 and 7241 states, no violation. Seven broken variants of the steps are each caught.
  - End to end (FA1 to FA4): all pass, with real encrypted folders.
  - Next: one more run after small changes, then the commit.
- 2026-12-26T16:17Z Stages 3 and 4 are built and committed on base/first-account (c782b6df4), not pushed.
  - Unit tests: 239 pass. End to end, FA1 to FA4: pass four times out of four on a private stand of the real service in the build machine. An earlier run failed there because that machine makes no device nodes for mappings; the stand now has the kernel's own.
  - Not verified: an image, a real power cut, the 30 minutes at their full length, x86_64.
  - The registry line of rouge-setup fails service-check until the installer's element is merged with it.
  - Three points for the coordinator are in the report.
- 2026-12-26T16:17Z blocked: The first account (base/first-account, c782b6df4) waits for the OS coordinator's review and three rulings, which are in the agent's report.
- 2026-12-26T16:29Z started
- 2026-12-26T16:33Z The first account's code is read by the OS coordinator and by both outside readers. The design stays; one list of review points is with its author.
- 2026-12-26T16:43Z Review points repaired in the worktree, not committed yet.
  - 243 unit tests pass (239 before); the two searches now run three ways of making the account, 21,897 states, none wrong.
  - Next: deliberate breaks, the end-to-end test, the 65 root tests.
- 2026-12-26T17:11Z All 18 deliberate breaks are caught by the unit tests; FA1 to FA4 pass once on the private stand.
  - The root tests run now, then three more end-to-end repeats.
  - A first root run was stopped: it shared its scratch folder with a leftover run of my own. Each has its own folder now.
- 2026-12-26T17:21Z The review points are repaired and committed on base/first-account, local (03131e05c).
  - 243 unit tests pass, and all 65 root tests.
  - The searches run 21,897 states, none wrong; 18 of 18 deliberate breaks are caught.
  - FA1 to FA4 pass 4 of 4 times on the private stand.
  - Not run: an image, x86_64, a real power cut, the full 30 minutes.
- 2026-12-26T17:21Z blocked: The repaired first account (base/first-account, 03131e05c) waits for the OS coordinator, who takes it into the joint branch with T1307 and T1621.
- 2026-12-26T17:54Z blocked: The repaired first account is in the third joint branch with T1307 and T1621, whose account tests are running. It lands with the next full run.
- 2026-12-26T18:07Z started
- 2026-12-26T18:07Z The watch of the computer's answers (stage 1): a change is not to be lost for good when it comes while the program ends. Branch base/computer-watch, from main.
- 2026-12-26T18:11Z On main, test CA1 was red once (run 51980147880): of four settings changed one right after the other, three were kept but applied only at the next start. The cause is found, the repair is being made, with a test that brings the case about on purpose.
- 2026-12-26T18:23Z The watch of the computer's answers is repaired on base/computer-watch, local.
  - A small unit now stands between the watch and the program, so a change that comes while the program ends is applied right after it.
  - On a real systemd (259), with the program held at its end: before 3 of 3 changes were lost, now none. In random bursts under load: before 12 of 60, now 0 of 260.
  - CA4 is new and does the same on the image; it has not run yet, since the Mac's memory allows no machine now.
- 2026-12-26T18:23Z blocked: Two branches wait for the OS coordinator: base/first-account (in the joint branch) and base/computer-watch (the watch of the computer's answers, with CA4 to run on an image).
- 2026-12-26T18:27Z Read and accepted: base/computer-watch (a change that comes while the last one is being finished). In the fourth joint branch, base/joint-4, with CA1 to CA4 running on an image now.
- 2026-12-26T19:51Z The repair of the change that could be lost while the program ended: the image builds with it and CA1 to CA4 pass on x86_64 (51989779103).
- 2026-12-26T20:38Z checked: The one narrow way in which the setup screen creates the first account, closed for good once one exists
- 2026-12-26T20:38Z The first account can be made by the setup's own user, once, on a computer that has none: on main, four tests pass. A person's own language and keyboard in their session are T1776.
- 2026-12-26T20:40Z blocked: On main: the first account and what the computer remembers. A small repair (a change that came while the last one was being finished) lands with the fifth joint branch. What is left is in T1757 (the setup starts by itself), T1775 and T1776 (a person's own keyboard and language).
- 2026-12-26T22:29Z On main: a change of the computer's settings that comes while the last one is being finished is applied too. The same fault turned one test red in two other runs today; this is its repair.
- 2026-12-27T16:15Z blocked: On main: the first account and what the computer remembers. What is left is in T1757 (the setup starts by itself) and T1776 (the keyboard at the sign-in screen).

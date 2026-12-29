---
id: T1540
title: Start-up: what a person sees when the computer cannot start
status: in-progress
owner: t1540-stop-round
area: os
created: 2026-12-25
updated: 2026-12-28T19:13Z
blocked: Its last piece, the rounded corners, lands with tonight's joint branch. After that only the web address of the help page is open, which the owner names in the morning.
parent: T054
---

## Goal

When a computer cannot start, or its sign-in screen cannot come up, a person sees what happened in plain words and what to do next. Today they would see a loop of restarts, a black screen, or a login prompt for an account that nobody can use.

Three moments are looked at together, since a person cannot tell them apart:
- every version on the disk fails to start;
- the system starts, but something it needs is broken, so that it stops in systemd's emergency mode;
- the system runs, but the sign-in screen never comes up.

It is settled before the sign-in screen goes into the product image (T1306).

## Choice

Two things about the screen for a computer that cannot start: does it look right, and which web address should it show for help?

What it is: when no version of the system starts any more, a person sees one screen that says so, with three choices: try again, try the earlier version, turn off. You chose its words on 26 December and asked for a way to get help from us.

The picture: build/t1540/pictures/cannot-start-1920x1080.png in the project's folder.

What is new in it since you chose the words:
- The text stands in the middle of the screen, in our own font, and is large enough to read on a 4K screen.
- At the right is a square code. The computer itself has no internet at that moment, so you point your phone's camera at it, and the phone opens the help page. The code holds the web address and a short number for the kind of failure and the version, nothing about you.

a) The look.
- Recommended: as in the picture.

b) The address.
Example: if our domain were example.com, the screen would say example.com/help.
This screen is a part of the system that an old computer keeps for years, without updates. So the address can never change once it is out there: the domain has to be ours, and be paid for, for as long as such computers exist. Short is good, because some people will type it.
- Recommended: /help on the project's own domain. I only need to know which domain that is.
- The other way: you choose it later. Nothing waits for it now, but no version for people can have this screen before that.

1. The screen is right. The address is /help on the project's own domain, which I name here
2. The screen is right. I choose the address later
3. I want something changed

Lean: 1

## Answer

- 2026-12-28T12:34Z option 1: The screen is right. The address is /help on the project's own domain, which I name here; Let's just round the QR Code.

## Done when

- [x] A design with the words on each screen, short enough for the owner to judge in a minute
- [ ] For each moment: what draws the screen, what it depends on, and how it is reached on purpose in a test
- [x] The owner's answer on the words and the choices is recorded

## Log

- 2026-12-25T09:30Z started
- 2026-12-25T09:32Z design written: every failed start counted and restarted, one signed screen when no version has a try left; read systemd's loader, emergency and bsod paths; no code. Three questions for the owner drafted
- 2026-12-25T09:33Z The design is read. One screen for all three moments is accepted, with its words as the proposal to the owner.
  - One part is changed: a healthy start writes nothing. A version is counted only after a start of it has failed.
  - A slow start is not a failed one: the sign-in screen gets several attempts and two minutes before a restart.
- 2026-12-25T09:48Z design corrected: a good version keeps no counter, a failure the system sees puts it on trial; the initrd can do it too (dracut hook, read in the test image's initramfs); table of two versions added
- 2026-12-25T09:48Z asked: When a computer cannot start, may it show this screen? Rouge first tries by itself: three starts of the newest version, then three of the version before. That takes a few minutes. Only when nothing starts does it stop and show: This computer could not start. It tried several times and then stopped to wait for you. Nothing has been deleted. > Try again Try the earlier version Turn off Choose with the arrow keys, then press Enter. This computer turns itself off in 5 minutes. Code A-1.20261224.2900 It is the same screen when the system starts but the sign-in screen never appears, for instance with a broken graphics driver. Nobody is offered a text login or a command line there. It draws without the system or the graphics driver, so it is plain white text on black. I recommend the first. The code at the bottom is what a person can read to someone who helps. (1: Yes, this screen with these words (Recommended); 2: Yes, but shorter: the first line, the three choices, and when it turns off; 3: Yes, and offer a text sign-in when only the sign-in screen is broken)
- 2026-12-25T09:48Z The corrected design is accepted. A version is counted only after a start of it has failed, and is set aside only once the other one has started well, so that a fault of the computer itself sets nothing aside.
  - Not covered: a version that was good and now stops at every start before anything of ours runs. It goes on restarting until a person holds the power button.
  - To measure before building: how long a first start with the Nvidia driver needs until the sign-in screen is there.
  - Building waits for the owner's answer.
- 2026-12-26T05:00Z One more case for these screens, found while testing the installer (T1561): an installation cut just before its very end.
  - The computer starts our kernel, finds no system, restarts after 90 seconds, and does that again and again without a word.
  - It should say that the installation did not finish, and that the USB stick starts it again. Nothing is lost: the stick takes such a disk as it is.
- 2026-12-26T11:29Z answered: option 1 (Yes, this screen with these words (Recommended)); Let's also provide some pointers to get help from us.
- 2026-12-26T11:30Z part 1 started: branch base/cannot-start, the screen program by itself
- 2026-12-26T11:30Z checked: The owner's answer on the words and the choices is recorded
- 2026-12-26T11:30Z The owner's answer is D425: this screen with these words, and pointers to get help from us.
  - The first part is started: the small signed program that draws the screen, with a code for the phone to scan and an address.
  - The address is not known yet. It is asked of the owner; nothing is held up by it.
  - The second part, counting the failed starts, waits for T054's first stage on main.
- 2026-12-26T12:08Z part 1 built: one C file with clang and lld-link from freedesktop-sdk, 9.7 KB, QR code made when shown; tests C1 to C6 pass in QEMU on both architectures; main's image jobs are done, so it may be pushed
- 2026-12-26T12:39Z part 1 pushed to base/cannot-start (be0b2fbcb), run 51948918845; pictures of both screens kept; seen in QEMU only
- 2026-12-26T13:03Z run 51948918845 green: both images, aarch64 lint, C1 to C6 under Secure Boot (2 min), unsigned program refused; not a full run; waits for the outside readings and the owner's look at the help words
- 2026-12-26T13:04Z The first part works and is signed; its selective run 51948918845 is green, also under Secure Boot. The coordinator looked at the pictures: the firmware's own letters are too small to read on a 4K screen and sit in a corner.
  - Before the owner sees it, the program draws its own letters, in one block in the middle, sized by the screen's height.
  - Still needed from the owner: the web address for help, and a look at the screen.
- 2026-12-26T13:05Z part 1, the look: the coordinator asks for our own letters in the desktop's font, sized by screen height; rework started on base/cannot-start
- 2026-12-26T13:56Z the new look is on base/cannot-start (0efb0077e), run 51954644507 green: own letters in the desktop's font, sized by screen height, pictures at five sizes; plain text without graphics; waits for the coordinator's and the owner's look
- 2026-12-26T14:01Z asked: Is this the screen for a computer that cannot start, and which web address does it name for help? The preview shows it as it is drawn today, by a small signed program that runs before the system. It is the screen you chose, with the pointer to help you asked for. What changed since your answer: - The words are drawn in our own font, in the middle of the screen, and grow with it. On a 4K screen the first form was too small to read. - A square code for a phone's camera stands at the right. It opens the help address and hands over the code of the failure. - The code is said once, in the sentence about help, and no longer on a line of its own. When an installation is cut off, the same screen says: The installation did not finish. This computer has no system on it yet. Put the USB stick in and restart to install again. What is missing is the address. It is built into the signed program, so it has to stay good for years: short, on a domain of ours, readable on a phone without scripts. The picture shows a stand-in, example.invalid. (1: The screen is right; the address is /help on the project's own domain, which I name here; 2: The screen is right; I choose the address later; 3: I want something changed)
- 2026-12-26T14:01Z checked: A design with the words on each screen, short enough for the owner to judge in a minute
- 2026-12-26T14:02Z reworded: Is this the screen for a computer that cannot start, and which web address does it name for help? The picture is build/t1540/pictures/cannot-start-1920x1080.png in the project's folder, with the other sizes and the installation's screen beside it. It is drawn by a small signed program that runs before the system. It is the screen you chose, with the pointer to help you asked for. What changed since your answer: - The words are drawn in our own font, in the middle of the screen, and grow with it. On a 4K screen the first form was too small to read. - A square code for a phone's camera stands at the right. It opens the help address and hands over the code of the failure. - The code is said once, in the sentence about help, and no longer on a line of its own. When an installation is cut off, the same screen says: The installation did not finish. This computer has no system on it yet. Put the USB stick in and restart to install again. What is missing is the address. It is built into the signed program, so it has to stay good for years: short, on a domain of ours, readable on a phone without scripts. The picture shows a stand-in, example.invalid. (1: The screen is right; the address is /help on the project's own domain, which I name here; 2: The screen is right; I choose the address later; 3: I want something changed)
- 2026-12-26T14:02Z The new look is built and signed (0efb0077e, run 51954644507 green, C1 to C6 with it). The coordinator has looked at it in three sizes and shown it to the owner. A full run comes before the merge.
- 2026-12-26T15:36Z The help page that the screen leads to is being built by the site's coordinator (T1712). It waits for the owner's answer on the address like the screen does.
- 2026-12-26T15:48Z The help page is on the site (T1712, 4702f45ec), read against the screen by the OS coordinator.
  - Right for a computer that cannot start. Two sentences on an unfinished installation are being corrected: the installer begins again and does not continue.
  - For part 2: after Restart with the stick in, many computers start from their own disk first and would show this screen again. Look whether the screen's Restart can start the stick itself.
- 2026-12-26T23:09Z For the second part, from the reading of T1757: a new computer whose setup ends again and again falls back to the text login, where nobody has an account. That is the same case as a computer that is neither new nor has an account: this screen takes over both.
- 2026-12-26T23:11Z The second half begins: a failed start counts itself and tries again, the screen's program reaches the disk, and the installer uses it. It rests on the setup branch (T1757), since both change what decides the first screen. The owner's word on the picture and the address is not needed for it.
- 2026-12-26T23:11Z part 2 started: base/setup-starts merged into base/cannot-start; the count and restart first
- 2026-12-26T23:17Z part 2, step 1 committed on base/cannot-start, not pushed: a start that stops in emergency or rescue mode is noted, counted and restarted; the other version is set aside only once this one is good. Self-tests pass; the VM test (G4) has not run yet.
- 2026-12-26T23:19Z part 2, step 2 committed, not pushed: the initramfs hook counts a start that fails there. Self-tests pass; VM tests G4 (running system) and G5 (initramfs) are written and have not run.
- 2026-12-26T23:27Z Steps 1 and 2 of the second half are written and read by the coordinator: a start that fails in the running system or before it is counted and restarted by itself. To change before the rest: one counting script for both places, and a version is also set aside when the other one has run for ten minutes.
  - Steps 1 to 3 go to main together: until the third is there, restarts have no end where nothing can be counted.
- 2026-12-26T23:29Z Steps 1 and 2 changed after review, committed, not pushed: one program counts in both places.
  - Tried in a container: emergency.target leaves nothing of an open session, so emergency mode restarts whoever was signed in.
  - Steps 1 to 3 go to main together, never without 3: the third restart of a start that cannot be counted asks for an entry that step 3 adds.
- 2026-12-26T23:35Z part 2, step 3 committed, not pushed: the screen is put on the EFI partition and kept there; the installer writes it first.
  - It cannot be a boot entry file: the updater replaces that folder at every update. The loader lists it from EFI/Linux instead.
  - Self-tests and both builds of the program pass. Not run: the screen's tests in QEMU, the image build, the installer's and the updates' VM tests.
- 2026-12-26T23:44Z Steps 1 to 3 read and accepted.
  - The screen lies in EFI/Linux and not among bootc's entries, because bootc replaces that folder whole at every update and its going back expects exactly two entries.
  - One program counts a failed start in both places.
  - Step 4 (no sign-in screen; a computer with neither an account nor a new state) is in work on the repaired setup.
- 2026-12-26T23:50Z part 2, step 4 committed, not pushed: a start that shows no sign-in screen is counted and restarted; the TEST image keeps its text login by one switch.
  - Unit tests of the screen rules and the self-tests pass. The VM tests and the image build have not run.
- 2026-12-26T23:52Z Step 4 read and accepted: a start that shows no sign-in screen counts as failed, after three attempts and two minutes, and only with a display connected.
  - The codes for the help page:
  - A, every version is out of tries and nothing says why.
  - B, the system stopped in emergency mode, or a unit the start needs failed.
  - C, no sign-in or setup screen could be shown, or the computer holds part of an account it does not know.
  - D, the first stage of the start failed.
  - E, the installation did not finish.
  - Both outside readings of the whole branch have started. Still to come: a test of C in a virtual machine, the image, a full run.
- 2026-12-26T23:52Z The wait for a screen starts no Python any more, and a VM test of a start with no sign-in screen is written (G6, under five minutes by estimate). Committed, not pushed; G6 has not run.
- 2026-12-27T00:07Z Both outside readings of the counting and the screen are in and judged:
  - Eleven points to repair, all where a start fails in a way the first design did not count with, and six tests to make stricter.
  - The order of the loader's list, the names of the entries and the programs' share of it hold.
  - The list is with the author; no push before the joint branch before it is on main.
- 2026-12-27T00:13Z review points repaired, committed, not pushed; setup-starts' new head merged in. Local checks pass; the image build and the VM tests have not run.
- 2026-12-27T00:27Z main merged in and pushed (7a0f73045), with images, integrity and updates tests; waiting for the run.
- 2026-12-27T02:42Z Run 52031430395: images built; C1 to C7 and G1 to G7 and the installer's screen checks pass. Two reds, neither from this work: G3 is the sound priority fault already tracked (T1810, its repair goes in with another branch); G26 is the setup's own test, repaired on its branch after the merged point.
  - Part G took 28 minutes, so G4 to G7 are now a part of their own (920a18be0); running just G and GF against that run's images (52045987581).
- 2026-12-27T03:04Z Run 52045987581: G (15 min) and GF (20 min) pass with G4 to G7 in their own part. The built initramfs holds systemctl, with poweroff linked to it, and the failed-start hook.
- 2026-12-27T03:06Z The work is finished and read; it lands with the ninth joint branch, after the setup's.
  - The full run's two red tests are not its own: one is the sound threads' priority (T1810, repaired in the eighth joint branch), one the setup's own test as it was then (repaired there since).
  - The updates part G was 28 minutes long and is two parts now: 15 and 20 minutes, both green.
  - Left as it is: the login service writes several times that the screen's file is not a system image. The screen is listed and starts all the same.
- 2026-12-27T03:06Z blocked: the eighth joint branch on main, then it lands with the ninth
- 2026-12-27T05:17Z blocked: In the ninth joint branch; its full run 52061671260 is under way. Then it is merged.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z On main (cea48e6ac): the screen, its codes A to E and the entry in the start menu. The owner's look at the picture and the address is still asked.
- 2026-12-27T08:56Z blocked: The owner's answer on the picture and on the address for help.
- 2026-12-27T10:11Z On main the lab's image was refused (run 52084267186): the check that no release shows the placeholder address took the lab's test key for a real one, so no new development image was published.
  - It now goes by what every test key says of itself, and its test uses the lab's own certificate. No branch could see this, since only main signs with that key.
  - The next landing publishes.
- 2026-12-28T02:10Z Two more English lines belong to the same answer. They are written on the text console when a start fails, before the screen:
  - "This computer could not finish starting. Trying again."
  - "This computer could not start. It turns itself off in 5 minutes."
  - All of these texts in the first release's eight languages would make the program that draws the screens about 350 KB, from 60 KB today (T172).
- 2026-12-28T11:04Z priority: high
- 2026-12-28T11:17Z reworded: Two things about the screen for a computer that cannot start: does it look right, and which web address should it show for help? What it is: when no version of the system starts any more, a person sees one screen that says so, with three choices: try again, try the earlier version, turn off. You chose its words on 26 December and asked for a way to get help from us. The picture: build/t1540/pictures/cannot-start-1920x1080.png in the project's folder. What is new in it since you chose the words: - The text stands in the middle of the screen, in our own font, and is large enough to read on a 4K screen. - At the right is a square code. The computer itself has no internet at that moment, so you point your phone's camera at it, and the phone opens the help page. The code holds the web address and a short number for the kind of failure and the version, nothing about you. a) The look. - Recommended: as in the picture. b) The address. Example: if our domain were example.com, the screen would say example.com/help. This screen is a part of the system that an old computer keeps for years, without updates. So the address can never change once it is out there: the domain has to be ours, and be paid for, for as long as such computers exist. Short is good, because some people will type it. - Recommended: /help on the project's own domain. I only need to know which domain that is. - The other way: you choose it later. Nothing waits for it now, but no version for people can have this screen before that. (1: The screen is right. The address is /help on the project's own domain, which I name here; 2: The screen is right. I choose the address later; 3: I want something changed)
- 2026-12-28T12:34Z answered: option 1 (The screen is right. The address is /help on the project's own domain, which I name here); Let's just round the QR Code.
- 2026-12-28T12:40Z The owner's answer of 12:34Z: the screen is right, the address is /help on the project's own domain, and the square code gets rounded corners.
  - The rounding is being made. The domain's name was not in the answer and is asked for again.
- 2026-12-28T12:41Z priority: cleared
- 2026-12-28T12:51Z The code's white square has rounded corners (base/stop-round, not on main yet). It goes with the eighteenth joint image. Left: the address, once its domain is named.
- 2026-12-28T12:52Z The white square behind the code and the chosen row now have smooth round corners (base/stop-round 0de501bc4, not pushed). Pictures: build/t1540/pictures/*-round.png, each read by a decoder. The full test has not run.
- 2026-12-28T12:57Z Review of the rounded corners begun: pictures, the whole screen test, the x86_64 boot and the diff (base/stop-round).
- 2026-12-28T13:09Z assigned: t1540-stop-round
- 2026-12-28T14:02Z Rounded corners reviewed (base/stop-round 6e7bda1c5, not pushed): canvas now sized for the corner tiles too; C1 to C7 pass on aarch64, x86_64 booted in QEMU, the code read from each picture at full and half size. Waits for the coordinator's reading.
- 2026-12-28T14:04Z Coordinator read the rounded corners; base/stop-round pushed with no run of its own (93511e81a), for the next landing and its full run. Left: the help page's address, which waits for the owner's answer on the domain.
- 2026-12-28T15:44Z The rounded corners are in the nineteenth joint branch, whose checks C1 to C7 compare the pictures. Left: the web address of the help page, which the owner names in the morning.
- 2026-12-28T17:24Z blocked: Its last piece, the rounded corners, lands with tonight's joint branch. After that only the web address of the help page is open, which the owner names in the morning.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z The rounded corners are on main (c679471ad, run 52346729081). Left: the help page's address, which waits for the domain's name.

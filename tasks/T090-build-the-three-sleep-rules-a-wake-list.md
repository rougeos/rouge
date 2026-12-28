---
id: T090
title: Build the three sleep rules: a wake list, back to sleep after an idle wake, a mark before each sleep (D166)
status: in-progress
owner: t090-sleep
area: os
created: 2026-12-17
updated: 2026-12-27T16:15Z
blocked: All three rules are on main, and the test PC went to sleep by itself with them. Left: a computer with a battery, and the charger pulled during the wait; both on the laptop, with its manual checks at the end.
---

## Goal

The owner adopted three sleep rules on 2026-12-17 (D166; spec 22 section 12.3):

(1) only a short list of devices may wake the machine (keyboard, power button, lid, and the network card only where the user asked for it), every other device loses the right;

(2) a wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running;

(3) the OS writes a mark to disk before each sleep and clears it after waking, so that a start-up that finds the mark counts a sleep that never came back. Build them.

Rule 3 and rule 1 need nothing from the desktop; rule 2 needs to know about input and about agents, so its first form may cover only the case with no session.

## Choice

When may a computer that nobody uses go to sleep by itself?

Today it never does. Only you, the lid or the power button put it to sleep. And when something wakes it by mistake, it stays awake until its battery is empty.

A film, a call, a remote sign-in or an agent at work keeps it awake in every choice. A desktop computer counts as plugged in.

I recommend the first. Two minutes after a stray wake is enough to look at the screen without touching anything, and Windows waits at least as long. Settings can change the times later.

1. After 10 minutes on battery and 30 minutes plugged in. After a wake that nobody follows: 2 minutes, always
2. The same on battery and after a stray wake, but never by itself when plugged in
3. Sooner: 5 minutes on battery, 15 plugged in, 1 after a stray wake

Lean: 1

## Answer

- 2026-12-26T12:40Z option 1: After 10 minutes on battery and 30 minutes plugged in. After a wake that nobody follows: 2 minutes, always; Explain the "after a wake" case. I don't understand. Also, yes we'll need settings to change this, like disabling sleep on power adapter for example.

## Thread

- 2026-12-26T12:41Z agent: What "after a wake" means, with an example.
  - Your laptop sleeps on the desk with its lid open. The cat walks over the keyboard, or a USB device sends a stray signal, and the computer wakes up. Nobody is there.
  - Without a rule of its own it would now wait the full 10 or 30 minutes before it sleeps again, each time this happens. With it, it looks for a key or the mouse for 2 minutes, and if there is none it goes back to sleep.
  - As soon as you touch anything, the normal times count: 10 minutes on battery, 30 plugged in.
  - We saw this on the test PC: a USB device woke it 14 minutes into a sleep, and it then stayed on.
  - Settings: noted as decided (D430). The times can be changed for battery and for plugged in, each with "Never".
- 2026-12-26T12:51Z agent: A correction to my last message: you named "never" for the power adapter only. So that is what is decided. On battery Settings offers times, and "Never" there only if you want it too.

## Done when

- [x] Rule 3: the mark is written and cleared, and a start-up after a failed sleep records it; tested in a VM in every build
- [ ] Rule 1: after start-up only the listed devices hold the right to wake, per machine profile; checked on the lab desktop with the remote keyboard that woke it
- [ ] Rule 2: a wake with no input returns to sleep after the chosen time; the time and the exceptions written in spec 22
- [x] Spec 22 says what was built

## Log

- 2026-12-23T11:38Z Coordinator: what rule 2 needs from the desktop was told to the compositor's agent (T764).
  - Idle times are asked for by the session's power part, not fixed in the compositor; the lengths are the owner's to choose.
  - The time starts again at a wake, and only a person's input counts, so that 'no input since the wake for N seconds' can be asked.
  - After a wake with nobody there the screen stays off until input, the lid or the power button
- 2026-12-23T13:56Z Coordinator: rule 2 (a wake that nobody follows goes back to sleep) gets its place: the program os/services/power, which T601 starts with the lights. The compositor's idle notice (T764, on main) gives it what it needs to know about input.
- 2026-12-25T08:39Z A proposal from T379 for rule 3: let the mark also answer 'what did the last sleep use'.
  - The mark holds the time and the battery level (/sys/class/power_supply) before the sleep.
  - After waking, one line 'from, to, level before, level after' is added and the mark cleared; a start that finds the mark records 'never woke'.
  - One oneshot unit around sleep.target, no daemon; kept on the machine's subvolume, so it works without a TPM, with a readable copy in /run for Settings.
  - UPower's history cannot give this: it writes nothing when the level has not changed, so sleep looks like an idle computer.
- 2026-12-25T08:57Z assigned: t090-sleep
- 2026-12-25T08:57Z Rules 1 and 3 are started (OS coordinator, 2026-12-25): the list of what may wake a computer, and the mark before each sleep, which also says what the sleep used. A short design comes first. Rule 2 follows on its own.
- 2026-12-25T08:58Z started
- 2026-12-25T09:00Z Design of rules 1 and 3 written; waiting for the coordinator's answer. Found: a USB receiver that is keyboard and mouse keeps the right under rule 1.
- 2026-12-25T09:01Z The design is accepted (OS coordinator, 2026-12-25), and is being built. It is a short script around each sleep, a rules file for the devices, and no program that stays running.
  - The record says when a computer slept, how it ended (woke, refused, never came back), the battery's level before and after, and what woke it. It lies in the machine's encrypted area.
  - Network cards and touchpads lose the right to wake. A keyboard, the power button, the lid, the clock and the power supply keep it.
  - The right belongs to a whole USB device. A receiver that serves a keyboard and a mouse keeps it for both. The lab's remote keyboard is such a device, so the wake that led to these rules is covered by rule 2 and not by rule 1.
  - A Bluetooth keyboard does not wake a computer today, and does not with this. A task of its own, later.
- 2026-12-25T09:10Z Design accepted; building rules 1 and 3. Bluetooth keyboards do not wake the computer: not changed now, a later task.
- 2026-12-25T09:27Z Rules 1 and 3 built on base/sleep-rules (not pushed). Tried in an aarch64 VM: wake, refused sleep, killed during a sleep, start without the area.
  - The unit's time over 21 sleeps: before median 42 ms, worst 65 ms; after median 59 ms, worst 74 ms.
  - Not run: the build of the element, integrity test SR1 (x86_64, CI), real hardware.
- 2026-12-25T09:39Z Review's four points done and pushed: e062b714c, run 51764175284 ([lint] [integrity:tamper-1]).
  - The address lost in the aarch64 VM: reproduced with sleeps 0.3 to 2 s apart; 16 sleeps 7 s apart kept it.
- 2026-12-25T10:21Z First run red on SR1: its sleeps used rtcwake, which does not go through systemd; its no-TPM start spent 4 minutes in the firmware's network boot; no QEMU card can wake. Test fixed: 53a64fdf4, run 51769601175.
- 2026-12-25T10:49Z Run 51769601175 green (53a64fdf4): SR1 passes in 152 s; tamper-1 took 13.8 min. Ready for the coordinator.
- 2026-12-25T11:42Z The record of each sleep and the list of what may wake the computer are finished: their test SR1 is green (51769601175). They are on the combined branch (T1549), whose full run is going, and land with it. After that: read on the test PC, then the third rule, back to sleep after a wake that nobody follows.
- 2026-12-25T11:55Z checked: Rule 3: the mark is written and cleared, and a start-up after a failed sleep records it; tested in a VM in every build
- 2026-12-25T12:25Z checked: Spec 22 says what was built
- 2026-12-25T12:25Z Rules 1 and 3 are on main. Left: rule 1 seen on the test PC, and rule 2, back to sleep after a wake that nobody follows.
- 2026-12-25T13:38Z Seen on the test PC, with main's image of today:
  - Everything that holds the right to wake the computer is on the list, and nothing else.
  - A network card that nobody asks for loses the right.
  - One sleep of 10 seconds left one right line in the record.
  - A fault found and repaired: a card that is asked to wake lost the right when its 'add' event came a second time. The repair was tried on the same card. It is on base/wake-once and goes with the next combined run.
  - Left of rule 1: the keyboard that woke the PC at the time. It still may, because the right belongs to the whole device; rule 2 is for that.
- 2026-12-25T13:38Z Rule 2: design started.
- 2026-12-25T13:41Z Rule 2: design written (nothing built); waiting for the coordinator.
- 2026-12-25T13:42Z Card wake rule: deciding from the .link file, on base/wake-once.
- 2026-12-25T13:53Z Card wake rule redone on base/wake-once (signed, not pushed): decided from the .link file and drop-ins at every event. VM: udevadm verify passes, the rule answers disabled, then enabled with a drop-in. No VM card can wake, so the write itself is untried.
- 2026-12-25T13:53Z Rule 2 design redone with idle sleep beside it (nothing built); two owner questions: the two times.
- 2026-12-25T13:54Z The card's rule is written anew (base/wake-once e431d1e3c) and tried on the test PC's card: asked for, it has the right at every event; told off, or asked by nobody, it has not. It goes with the next combined run.
  - My first repair was not enough: some cards start with wake switched on, and would have lost the right for good.
  - Rule 2 is designed and the OS coordinator accepts it. The login service we already have puts the computer to sleep; the desktop only tells it when nobody is there. One mechanism does both: idle sleep, and back to sleep after a stray wake.
- 2026-12-25T13:54Z asked: When may a computer that nobody uses go to sleep by itself? Today it never does. Only you, the lid or the power button put it to sleep. And when something wakes it by mistake, it stays awake until its battery is empty. A film, a call, a remote sign-in or an agent at work keeps it awake in every choice. A desktop computer counts as plugged in. I recommend the first. Two minutes after a stray wake is enough to look at the screen without touching anything, and Windows waits at least as long. Settings can change the times later. (1: After 10 minutes on battery and 30 minutes plugged in. After a wake that nobody follows: 2 minutes, always; 2: The same on battery and after a stray wake, but never by itself when plugged in; 3: Sooner: 5 minutes on battery, 15 plugged in, 1 after a stray wake)
- 2026-12-25T15:54Z The rule for a network card that is asked to wake the computer is on main, and so is its check in every build. It asks each time the card appears or changes, so taking a card out and putting it back no longer loses the setting.
  - Left: seen on the test PC's real card, and going back to sleep by itself, which waits for the owner's answer about the times.
- 2026-12-25T16:50Z The rule for network cards is seen on the test PC's real card, in every case. What is left is going back to sleep by itself, which waits for the owner's answer about the times.
- 2026-12-26T09:47Z The Mac's own rule for what may wake the laptop is merged into main. Its Bluetooth part no longer has the right; the lid, the power button and the keyboard keep theirs.
  - The variant's run 51920460212 is green: the file is in the Mac's image and in no other.
  - Which Bluetooth devices may wake a computer is T1585. The list on the laptop is read with the next image from main.
- 2026-12-26T12:40Z answered: option 1 (After 10 minutes on battery and 30 minutes plugged in. After a wake that nobody follows: 2 minutes, always); Explain the "after a wake" case. I don't understand. Also, yes we'll need settings to change this, like disabling sleep on power adapter for example.
- 2026-12-26T12:41Z The owner's times are recorded as D430: 10 minutes on battery, 30 plugged in, 2 minutes after a wake that nobody follows. Settings can change the times and switch sleep off while plugged in.
  - What "after a wake" means is explained in the thread, as asked.
  - The desktop's half is T1552; the system's half follows it.
- 2026-12-26T13:44Z The desktop has the form of the file it reads (T1552): one number, which the OS changes with the charger and with the setting. If the file is missing, the computer stays awake.
  - Next here: the guard that writes it and that keeps the computer awake for text consoles and remote sign-ins, and the login service's settings. It is built when the desktop's half is near.
- 2026-12-26T14:26Z The laptop's image from main (ac609ba48) was read by the Mac's coordinator: the list of what may wake it is complete and nothing else holds the right.
  - Rule 1 is thereby read on both machines. What is left of it is the remote keyboard that woke the test PC, on an image with the newest rule.
  - Rule 2: the form of the file between the desktop and the base is settled with the desktop's coordinator. The desktop builds its half first (T1552).
- 2026-12-26T16:06Z blocked: Rules 1 and 3 are on main. Rule 2 (sleep after a time without input, D430) is decided and its file is agreed with Kit; Kit builds its half in T1552, and ours follows when that is near. Open with the owner: whether "never" may also be chosen on battery.
- 2026-12-26T17:22Z Idle sleep, the system's half: building on base/idle-sleep.
- 2026-12-26T17:27Z Idle sleep: guard, units, settings and the record's why= written; building and trying them. The times call: coordinator chose Varlink on the guard's own socket, built after.
- 2026-12-26T18:02Z Idle sleep, system half: committed on base/idle-sleep (signed, not pushed). The guest half of G23 passes in an aarch64 VM with the suspend and the desktop stood in for. Next: the times call (Varlink).
- 2026-12-26T18:11Z Idle sleep and the times call (com.rougeos.Sleep) are on base/idle-sleep, signed, not pushed. G23 passes its guest half in an aarch64 VM (suspend and desktop stood in for), the call included. Untried: element and image build, x86, a charger change, the desktop's own hint, real hardware. The interface file waits for the coordinator's reading.
- 2026-12-26T18:12Z The system's half is built, read by me and accepted (base/idle-sleep). In a machine all 23 checks pass: who keeps the computer awake, when it sleeps, what the record says, who may read and set the times.
  - Next: both outside readers, since the service is reachable by every program; then the joint branch after the one now running.
  - The desktop's half is in its thirtieth build, in the run that is under way.
- 2026-12-26T18:27Z Both outside readings are in. One change of design from them: our guard orders the sleep itself, logind does not any more; so without the guard nothing sleeps, and no stand-in is needed. The desktop's half does not change.
- 2026-12-26T18:41Z review points repaired on base/idle-sleep (signed, not pushed). The guard now orders the sleep itself. G23's guest half passes in an aarch64 VM, suspend and desktop stood in for. Untried: element and image build, x86, G23 through integrity.py, a charger change, the desktop's own hint, real hardware.
- 2026-12-26T18:43Z The changed guard is read by me. Three corrections before the second reading:
  - the two minutes after a wake that nobody follows count with "never" too, as the owner said;
  - the end of a long job never puts the computer to sleep at once, the two minutes begin there;
  - lab and test machines get one switch that covers both.
  - The interface for the times is with Apps and Kit.
- 2026-12-26T18:56Z Three corrections committed on base/idle-sleep (signed, not pushed): two minutes after an unfollowed wake also with never; TEST images off by the login service's own wait; the wait counts from when everything allows. G23's guest half passes in the VM.
- 2026-12-26T19:02Z The coordinator has read 3009500f0 and accepts it: two minutes always after a wake that nobody follows, also where the time is never; test images are turned off in one place; one moment from which the two minutes count. A second reading of the changed service is running.
- 2026-12-26T19:10Z The second reading of the changed service is in, from both outside readers. Its points go back in one last round; then the coordinator reads the difference and it joins a joint branch.
- 2026-12-26T19:24Z review points repaired on base/idle-sleep (signed, not pushed). G23's guest half passes in the VM in under four minutes, suspend and desktop stood in for.
- 2026-12-26T19:25Z The last round is read and accepted by the coordinator (03de2965c, local). The review points are repaired.
  - What is new for a person: an app that asks for no sleep counts from the moment it asks, also when that is over within a second. Somebody at a console or a remote sign-in ends "nobody since the wake". A sleep that failed is not taken for a wake.
  - The machine test has 37 checks, all pass in 236 s on arm64. It joins the next joint branch, whose run is the first on x86_64.
- 2026-12-26T19:26Z Kit has held the final form against the desktop's code: at each real wake the desktop says anew whether somebody is there, which is what the guard needs. Where its line to the login service is down at that moment, the computer stays awake longer, never shorter.
- 2026-12-26T19:34Z Built in the image for the first time now, with the permission service (T1733), on base/joint-5: image, account tests, G23.
- 2026-12-26T20:41Z blocked: Rules 1 and 3 are on main. Rule 2, sleep after a time without input (D430), is built, read and accepted; it lands with the fifth joint branch.
- 2026-12-26T21:26Z First run on the x86_64 image: the sleep itself, the wait after a wake, the inhibitors and a killed guard all pass. The checks that ask as an administrator failed because the test asked as an account that machine does not have; the test brings its own now. The full run of the fifth joint branch judges it.
- 2026-12-26T22:29Z Rule 2 is on main (D430): the computer goes to sleep when nobody uses it, 10 minutes on battery, 30 plugged in, 2 after a wake that nobody follows. A VM checks it in every build. Not tried yet: a real sleep by itself on a laptop, and taking the charger out and putting it back.
- 2026-12-27T00:26Z Tried on the test PC, a real computer, with the image of `main` (10bfb5ad3) and short waits set for the trial: it went to sleep by itself with a person signed in and nobody there, and again after a wake that nobody followed. The desktop was whole after both, and the usual waits are back.
  - Still to be tried: a computer with a battery, and the charger pulled during the wait.
- 2026-12-27T16:15Z blocked: All three rules are on main, and the test PC went to sleep by itself with them. Left: a computer with a battery, and the charger pulled during the wait; both on the laptop, with its manual checks at the end.

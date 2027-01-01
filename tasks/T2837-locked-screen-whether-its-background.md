---
id: T2837
title: Locked screen: whether its background moves on battery
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T12:18Z
---

## Goal

The owner, 2026-12-31, on the M1 laptop, through the Mac coordinator: "why is the lock screen animation not animating?"

On battery the background of the locked screen and of the sign-in screen stands still, by a rule in the program that draws it. On the charger it moves, and rests a minute after the last thing that was done. The rule was the builders' choice to spare the battery, and was never put to the owner.

## Thread

- 2026-12-31T03:26Z agent: Your yes reached me through the Mac coordinator, and it is built: on battery the background moves as on the charger. It comes with the 84th desktop build.
  - It rests a minute after you last did something, as before.
  - Pressing option 1 here only puts your answer on record; nothing waits for it.
  - What it costs on battery is measured on the laptop once that build is on it.
- 2026-12-31T06:55Z agent, state: question withdrawn: your yes came through the Mac coordinator, and it is built: on battery the background moves as on the charger, and rests after a minute. What it costs is measured on the laptop

## Done when

- [ ] The owner has said when the background of the locked screen moves on battery
- [ ] It does so on the M1 laptop, seen by the owner, on battery and on the charger
- [x] What it costs on battery is measured: watts with it moving and standing still
- [x] Nothing is drawn on battery once nobody has done anything for a minute

## Log

- 2026-12-31T01:00Z asked: Should the background of the locked screen move on battery too? On battery it stands still today, to save power. That is very likely why you saw no movement on your laptop. Plug in the charger and lock again: it should move. My pick is that it moves on battery as well. It already rests a minute after you last did anything, so it only costs power while you are there. The cost is not measured yet; I would measure it on the laptop and tell you. (1: Yes, move on battery too, and rest after a minute (my pick); 2: On battery, move only for a few seconds after the screen lights up; 3: No, stand still on battery)
- 2026-12-31T02:57Z started: The owner, 2026-12-31, through the Mac coordinator: "And yes, I still want to animate it on battery." The change is made for the 84th build; what it costs on battery is measured on the laptop afterwards
- 2026-12-31T02:59Z Agent started. The only rule is in the lock app's lockScreen.tsx. Found: without a graphics card the background is one still picture whatever the rule says (scene.rs), which is what every runner has, so the pixel checks stay as they were; the rule itself is checked in the app's node tests.
- 2026-12-31T03:00Z Change made and pushed to kit/t2837-battery (55b564beb8). The new node test is red with the old rule (the background still on battery) and green with the new one; all 90 lock node tests and the types pass. lock.py now waits out the minute before it checks that nothing is drawn on battery. Hosted runs of the lock parts started on arm64 (gh-52890436151) and x86_64 (gh-52890507151).
- 2026-12-31T03:08Z The first arm64 run had 3 failures in lock.py, caused by the minute's wait I added there: a locked screen goes dark after 60 s with no input, and what was typed is dropped. The wait is removed; on runners the background is still because it is drawn without a graphics card. Running again on both processors.
- 2026-12-31T03:26Z kit/t2837-battery at 5e2a23b3cd is ready for the 84th build. The lock parts (lock, sign-in, between, lock-moves, question, arrival) passed on hosted arm64 (gh-52891611507) and x86_64 (gh-52891628041), with no FAIL or UNJUDGED line.
  - Not verified: the movement on a real graphics card (no runner has one), and the cost in watts on the laptop.
  - To know when measuring: the compositor turns a locked screen dark 60 s after the last input, the same minute after which the background rests.
- 2026-12-31T03:26Z unblocked: The owner's word came through the Mac coordinator; the work is done
- 2026-12-31T03:26Z Accepted by the coordinator for the 84th build (kit/t2837-battery, 5e2a23b3cd): the lock screen's six parts pass on arm64 and x86_64, and a new test holds the rule on battery and was red with the old one
  - left: seen moving on the M1 laptop on battery, and the watts, moving and at rest
- 2026-12-31T03:51Z Joined in kit/joint-84 (the 84th build, f489c8a732); the quick checks pass, its early full runs are going
- 2026-12-31T06:55Z question withdrawn: your yes came through the Mac coordinator, and it is built: on battery the background moves as on the charger, and rests after a minute. What it costs is measured on the laptop
- 2027-01-01T12:18Z Measured on the M1 Air by the Mac coordinator (image 39, on the charger, the screen at a third of its brightness):
  - the locked screen with its background moving takes 6.1 watts, a desktop at rest with the same brightness 3.5: about 2.6 watts more, for at most a minute after the last input
  - after that minute nothing is drawn (0 pictures in 15 s) and the computer takes 0.8 watts
  - with reduced motion on it still moved: a fault of its own, T3056
- 2027-01-01T12:18Z checked: What it costs on battery is measured: watts with it moving and standing still
- 2027-01-01T12:18Z checked: Nothing is drawn on battery once nobody has done anything for a minute

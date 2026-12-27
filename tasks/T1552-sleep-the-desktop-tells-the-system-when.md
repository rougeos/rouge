---
id: T1552
title: Sleep: the desktop tells the system when nobody is there
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T20:25Z
parent: T090
---

## Goal

The desktop tells the login service when nobody is there, so that an unused computer can go to sleep by itself, and go back to sleep after a wake that nobody follows (T090, rule 2).

The compositor is the one that can say it. It sees the input, it runs at the sign-in screen and behind the lock, and it says "in use" when it starts. A helper program that died after saying "idle" would put a computer to sleep that someone uses.

The OS does the rest: the login service's settings, the two times in a file the compositor reads, a guard for text consoles and remote sign-ins, and the word in the sleep record.

The times wait for the owner's answer in T090. The mechanism does not depend on them.

## Done when

- [x] The compositor sets logind's idle hint on its own session: idle after the time it is given without input, in use at the first input, and in use when it starts
- [x] What keeps the screen on, as a film does, also keeps the session in use
- [x] After a wake it says in use and at once idle again, so that the wait begins at the wake
- [x] A compositor that stops or hangs never leaves the session marked idle while someone uses it; the way is agreed with the OS

## Log

- 2026-12-25T13:55Z Agreed with the desktop's coordinator:
  - It comes after step 3 of T426, on the same connection to the login service.
  - What counts is: nobody is there, and nothing keeps the screen on. So a film never lets the computer sleep.
  - A compositor that hangs cannot take its word back. The proposal is the watchdog of its unit: it is ended and started again, and says in use. No second program. Settled when step 3 is on main.
- 2026-12-26T13:44Z The form of the file, from the OS (T090, D430). It is one number and not two times, so the desktop never has to ask about the charger.
  - /run/rouge/sleep/idle-after, one line: a whole number of seconds, or the word never. Everyone may read it. It is replaced as a whole.
  - The number is how long without input until the session says idle. The login service's own two minutes are taken off already: 480 on battery, 1680 plugged in, as long as nothing else is set.
  - When the charger is plugged in or pulled out, or the setting changes, the OS writes the new number. A change starts the wait again.
  - never: the session does not say idle for want of input. After a wake it still says in use, and at once idle, so that the two minutes count (D430).
  - No file, or something else in it: as never, with one line in the log.
  - Test images say never.
- 2026-12-26T13:44Z The base system's half is settled: a file says after how many seconds without input the desktop reports that nobody is there, or never. The desktop counts from the last input, or from the end of what kept the screen on. Built after the lock with the password is on main.
- 2026-12-26T16:15Z started
- 2026-12-26T16:15Z Started, on top of step 3 of T426, whose connection to the login service it uses. A proposal for the case of a desktop that hangs is with the OS: watched by its unit only while it says that nobody is there.
- 2026-12-26T16:21Z Agreed with the OS, and written on kit/t1552-nobody-there (727de03cd); the first trial runs, with seven deliberate faults.
  - The login service is told after the time in the file, and at once after a wake that nobody follows. A new number in the file moves the wait; only an input takes back what was said.
  - While that stands, and only then, the compositor's unit is watched: 5 minutes without a sign of life, one a minute. That a hung program is ended by it and started anew was seen with a stand-in under a real service manager.
  - It lands after step 3 of T426, whose connection it uses.
- 2026-12-26T16:34Z Trial gh-51974971455: 450 unit tests, and the new check green once (with the three beside it) and red once by a fault of its own: two pretended sleeps came faster than the word of the first was read. Separated. The next trial runs it five times and puts seven faults in (gh-51976026306).
  - The words to the service manager were tried under a real one with a stand-in: watched only from the word on, off again with 0, a hung program ended and started anew.
  - It is on the session's page as point 8 of the compositor's contract.
- 2026-12-26T16:53Z Trial gh-51976026306: each of the seven faults is caught by the line meant for it, and 450 unit tests pass. The check was red in three of its five runs without a fault, for two faults of its own kind: a clock started after the change instead of before it, and a file read twice where a disk changes its time stamp after it was put in its place. Both repaired; ten runs in a row are under way (the next job).
- 2026-12-26T17:07Z Ten runs of the check in a row are green (gh-51978424920, hosted arm64), and the whole of its step's neighbours once: 183 lines, no failure. The job itself was red for two lines of the linter in the restore work underneath (T426), which are repaired there.
  - It waits for T426's last repairs, and then both have their whole runs in the thirtieth build.
- 2026-12-26T17:34Z On the thirtieth build's tree: 496 checks on x86_64, none failing, the step of the sleep signal among them (gh-51980506410). The whole runs are running.
- 2026-12-26T17:48Z A fault in the log, found on the build machine: a file with the times that is missing is told twice when the folder changes twice. The times and the signal to the login service are right. The repair comes with T1739, in the build after this one.
- 2026-12-26T18:01Z checked: The compositor sets logind's idle hint on its own session: idle after the time it is given without input, in use at the first input, and in use when it starts
- 2026-12-26T18:01Z checked: What keeps the screen on, as a film does, also keeps the session in use
- 2026-12-26T18:01Z checked: After a wake it says in use and at once idle again, so that the wait begins at the wake
- 2026-12-26T18:01Z checked: A compositor that stops or hangs never leaves the session marked idle while someone uses it; the way is agreed with the OS
- 2026-12-26T18:01Z done
- 2026-12-26T20:25Z On main with the thirty-first build: a file with the sleep times that is missing is told of once in the log.

## Result

On main with the thirtieth build (4f3325d13).

After the time the base system gives, without any input, the desktop tells the login service that nobody is there. The first input takes it back. A film that keeps the screen on keeps the machine awake too. After a wake that nobody follows it says so at once.

While nobody is there the desktop is watched: five minutes without a sign of life, and it is started anew.

Checked with stand-ins for the login service and the service manager, on both processor types. Not yet seen: a real computer going to sleep by it, and a desktop that truly hangs. The base system's own session test looks at both once its image has this build.

A line in the log can come twice when the file with the times is missing. The repair is in T1739.

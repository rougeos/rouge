---
id: T2603
title: Screen reader: the two keys that turn it on, and the screens that speak for themselves
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T03:56Z
parent: T2423
priority: high
---

## Goal

The owner decided on 2026-12-29 that a built-in screen reader is part of the first release (T2423), turned on by Command-F5; Command-Option-S works too.

As agreed with the base: the reader is stopped while the screen is locked, and the locked screen, sign-in and setup speak for themselves, only while the reader is on.

It starts when the base has said how the reader and the voice are started and spoken to.

## Choice

Two choices about the screen reader before anyone is signed in.

**Setup and the installer.** They were to speak with words of their own, like the lock screen. We would now rather run the screen reader itself there: these are whole forms with lists and text fields, and nobody's data is on them yet. The lock screen and sign-in keep words of their own.

**Sign-in after a restart.** It could remember that the reader was on. Who needs it then hears the screen at once, without looking for the key. The computer also speaks then for anybody who sits down at it, until the key is pressed.

1. The reader in setup and the installer, and sign-in remembers
2. The reader in setup and the installer, and sign-in starts silent
3. Words of their own in setup and the installer, and sign-in remembers
4. Words of their own in setup and the installer, and sign-in starts silent

Lean: 1

## Answer

- 2026-12-30T03:35Z option 1: The reader in setup and the installer, and sign-in remembers; How do other OSes manage screenready on lock screen after restart?

## Thread

- 2026-12-29T19:30Z agent: I told you today that Command-F5 also turns the screen reader on at sign-in. That was wrong: it works on the desktop and on the locked screen, and not yet at sign-in or in setup. That part is being built now.
  - One choice I made for the locked screen: while you type your password, you hear a sound when the field gets its first letter and when it is emptied, but not one for each letter. Otherwise another program could record the sounds and learn how long your password is. Say so if you want it differently.
- 2026-12-30T03:36Z agent: Thank you, both are being done. How others handle it, from their own help pages where I found them:
  - **Mac:** the reader at the login window is a setting of its own, in Lock Screen, Accessibility Options. It holds for everybody on that Mac, across restarts. Command-F5 also turns it on there. With an encrypted disk, the first screen after a restart is a simpler one. On Intel Macs Apple says the reader does not work there, only beeps and short speech. On newer Macs it is a cut-down reader, by what users report.
  - **Windows:** a setting too, "Start Narrator before sign-in for everyone". It is off until somebody turns it on.
  - **GNOME:** I found no setting for it, only old reports of people editing a system file.
  - So on the Mac and Windows a person has to find that setting first. Ours remembers by itself, and has no simpler first screen: our disk opens at the same sign-in screen for everybody.
- 2026-12-30T03:56Z agent: A correction to my last message: I wrote that we have no simpler first screen before sign-in. That holds for the usual start. When the computer asks for a recovery key as it starts, that screen comes before the system runs, and it has no voice in version 1. That is the known gap of D478. A person who cannot see needs help there, much as on an Intel Mac with an encrypted disk.

## Done when

- [ ] Command-F5 and Command-Option-S turn the reader on and off on the desktop, at sign-in, in setup and on the locked screen, and no app can take either key
- [ ] Sign-in, setup and the locked screen speak what has the keyboard while the reader is on, and never a letter of a password
- [ ] Only the system's own reader gets the reader's keys, and none while the screen is locked; both outside readings are done

## Log

- 2026-12-29T11:38Z The base's plan, agreed (D478): one unit of the image runs the reader, and the compositor alone starts and stops it. Our screens speak to the voice's service in plain text. The compositor knows the reader by the unit its process runs in, never by its name on the bus.
  - In pieces: 1. the keyboard interface with the check of the caller (starts now); 2. the two keys, start and stop, stopped at the lock; 3. sign-in, setup and the locked screen speak.
- 2026-12-29T11:38Z assigned: reader-keys
- 2026-12-29T11:39Z started
- 2026-12-29T11:39Z reader-keys: started on piece 1 (keyboard interface and caller check), branch kit/t2603-reader-keys.
- 2026-12-29T11:47Z Pushed kit/t2603-reader-keys (de2e1a463a on a TEMPORARY draft of rouge_peer::is_in_user_unit); one hosted job for each processor started.
- 2026-12-29T12:31Z reader-keys: piece 1 is on kit/t2603-reader-keys (ca9a9d345a), not landed; it includes a TEMPORARY draft of rouge_peer::is_in_user_unit that the base's own replaces.
  - Hosted jobs gh-52516479448 (arm64) and gh-52516491019 (x86_64), each: screen_reader 0 failed, 8 faults seen red, 15 other key, lock and shell steps 0 failed, 720 unit tests passed, clippy clean.
  - Not run: the desktop workflow, an image build, a real Orca.
- 2026-12-29T12:41Z First piece, the keyboard interface, is built (kit/t2603-reader-keys, ca9a9d345a): 0 red on both processors, with each fault seen red. Read by the coordinator.
  - Password fields in apps: no exception. The system's own reader hears each key there, as it does elsewhere; what it says aloud there is looked at with the real reader.
  - Before it lands: one more condition on who may call, then both outside readings. Not in the 72nd.
- 2026-12-29T12:56Z reader-keys: the reader is its unit's main process, and what it asked is forgotten as that process changes (kit/t2603-reader-keys, 92c22261a1).
  - Jobs gh-52523007578 (arm64) and gh-52523018500 (x86_64): screen_reader 0 failed, both new rules seen red, 720 unit tests passed, clippy clean.
- 2026-12-29T12:58Z The caller must now be the unit's main process (92c22261a1): 0 red on both processors, the new condition seen red when taken out. Read by the coordinator; both outside readings are under way.
- 2026-12-29T13:05Z Both outside readings are done. They have findings, all in code that is not on main; one round of repairs starts, by a new agent on the same branch. Then the piece lands after the 72nd.
- 2026-12-29T13:12Z t2603-repairs: the reader's registrations now end with its service, calls and signals are handled in turn, and what is asked is bounded (kit/t2603-reader-keys, 1ce5b7dd36). Hosted jobs gh-52528012317 (arm64) and gh-52528024987 (x86_64) started.
- 2026-12-29T13:47Z t2603-repairs: done on kit/t2603-reader-keys (6ac1f2d605), not landed. Jobs gh-52532156183 (arm64) and gh-52532187185 (x86_64): screen_reader 0 failed, 726 unit tests passed, clippy clean with and without the check's features. Faults and the other key steps: gh-52528012317 and gh-52528024987, at 1ce5b7dd36.
- 2026-12-29T13:48Z The repairs after the outside readings are in the branch (6ac1f2d605); 726 unit tests and the check pass on both processors. Much of it is new, so both outside harnesses read it a second time now.
  - It lands together with the next piece, the shortcut that stops the reader, in the 74th build and not in the 73rd: without that shortcut a reader that hangs could keep its keys.
- 2026-12-29T13:48Z assigned: kit-coordinator
- 2026-12-29T13:57Z The second outside readings are done and settled by the coordinator: nine small repairs in the first part, among them that no key is lost when the reader takes none, and that modifiers always reach the app. An agent has them, with a try of the real reader against it.
  - The second part starts beside it (kit/t2603-reader-switch): Command-F5 and Command-Option-S, start and stop, off while the screen is locked.
- 2026-12-29T14:01Z reader-repairs-3: started the last round on kit/t2603-reader-keys.
- 2026-12-29T14:02Z reader-repairs-3: the changes are pushed to kit/t2603-reader-keys. Hosted checks follow.
- 2026-12-29T14:04Z reader-switch: the two keys, the start and stop of the unit, the stop at the lock and the kept choice are built (kit/t2603-reader-switch). Checks are next, on hosted runners.
- 2026-12-29T14:20Z reader-repairs-3: a real Orca 50.3 with libatspi 2.60.8 registered and got its keys on a hosted arm64 runner (gh-52538029890). It sent 464 key strokes of the 512 allowed. The reading of the interface's properties is answered as unknown and libatspi goes on.
- 2026-12-29T14:26Z reader-switch: the first hosted arm64 run had 732 unit tests and every other key, lock and shell step green. The new step had a race of its own with the compositor's write, now repaired (aef3aa868f). Runs on both processors, and the runs that take each rule out, are under way.
- 2026-12-29T14:37Z reader-repairs-3: done on kit/t2603-reader-keys (9c20bea881), not landed.
  - Jobs gh-52539903038 (arm64) and gh-52539917148 (x86_64): screen_reader 0 failed, 733 unit tests passed, clippy clean with and without the check's features, 16 key, lock, shell and dock steps 0 failed.
  - Jobs gh-52536786467 and gh-52539932972: each new check seen red with its change taken out.
  - Not run: the desktop workflow, an image build.
- 2026-12-29T14:37Z The last repairs of the first part are done and read by the coordinator (kit/t2603-reader-keys). 733 unit tests and 31 lines of the check pass on both processors.
  - The real reader, Orca 50.3, was tried against it: Insert and T reached the reader and not the app, plain keys and Control reached both.
  - It asks for 464 combinations of keys at its start. The limit was 512 and is 4096 now.
  - Left before it lands: both parts together, the base's own check of the caller in place of our draft, and a try on an image with the reader's unit.
- 2026-12-29T14:37Z assigned: kit-coordinator
- 2026-12-29T15:16Z reader-switch: the second part is done on kit/t2603-reader-switch (76261485a0), not landed.
  - x86_64 (gh-52541025462): 732 unit tests, clippy clean both ways, the new step 30 checks, screen_reader and 18 other key, lock and shell steps 0 failed.
  - arm64: gh-52538154668 (the other steps 0 failed) and gh-52546268399 (unit, clippy, the new step, screen_reader).
  - Each new rule was taken out once and seen by the checks, nine in all (gh-52541011992).
  - The launcher's and the shortcuts list's parts: 93 passed, 0 failed (gh-52548342874).
  - Not run: the desktop and kit workflows, an image, a real unit or reader, a real keyboard.
- 2026-12-29T15:18Z The second part is built and read by the coordinator (kit/t2603-reader-switch): Command-F5 and Command-Option-S turn the reader on and off.
  - The compositor starts and stops the reader's unit itself, one order at a time, and the newest wish wins. Locking stops it; unlocking starts it again if it is on.
  - Off frees the keyboard at once, before the unit has stopped. A reader that keeps ending is tried 5 times in a minute and is then off.
  - Both parts are joined for the 74th build (kit/joint-74). Running now: the checks on both processors, the real reader once more, and the last outside reading.
  - Left after that: what is said and shown when it is turned off, its page in Settings (T2604), and speech at sign-in, setup and the lock.
- 2026-12-29T18:47Z On main (6e252fc20d): the two keys, on the desktop, at the lock and at sign-in, read by both outside harnesses. Left: sign-in, setup and the locked screen speak by themselves.
- 2026-12-29T19:04Z speaks: started the study for the screens that speak for themselves (branch kit/t2603-speaks); a short voice trial on a hosted runner follows.
- 2026-12-29T19:29Z speaks: the plan is on kit/t2603-speaks (kit/docs/proposals/speech-before-sign-in.md), not landed.
  - Recommendation: the compositor alone speaks, with words the drawing program sends it; 6 pieces.
  - Found: the two keys are not started in the sign-in session or in setup (compositor main.rs, a person's session only), which the board's last entries suggest they are.
  - Voice trial (gh-52596053888, hosted arm64, Fedora builds of the image's versions): first sentence 221 ms, later 67-69 ms, cancel to silence 22 ms, about 70 MB.
- 2026-12-29T19:30Z Correction by the coordinator: the two keys work on the desktop and at the locked screen, and not yet at sign-in or in setup. The commit on main (6e252fc20d and before it) and the entry of 18:47 say "at sign-in" too, which is wrong: the code starts them in a person's session alone. The study found it.
  - The study is read: kit/docs/proposals/speech-before-sign-in.md, on its way to main. The compositor speaks, in the sentences that the lock's program draws; the words go to the voice's socket on a thread of its own, and nothing ever waits for it.
  - Settled by the coordinator: at the lock one mark is heard when the field fills and one when it empties, none for each letter, as a program of the person's could record the sound and count the keys. At sign-in and in setup, one mark a letter.
  - Asked of the base: sound at sign-in and in first setup on the compositor's word alone, units for the installer's stick, a volume that can be heard, and a place that keeps the reader on over a restart.
  - Next: the keys at sign-in and in setup, then the compositor's speaker against a stand-in voice. Both outside harnesses read them before they land.
- 2026-12-29T19:34Z The plan has the list that the base's coordinator asked for: each place where a secret is typed or shown and each kind of system question, with what the voice and the reader may say of it, and how a test proves it with a marker. The base takes the six requests as a task of its own, for an image after the 31st.
- 2026-12-29T19:34Z asked: Setup and the installer were to speak with words of their own, like the lock screen. We would now rather run the screen reader itself there: these are whole forms with lists and text fields, and nobody's data is on them yet. The lock screen and sign-in keep words of their own. May we plan it that way? (1: Run the screen reader in setup and the installer; 2: Keep words of their own there too)
- 2026-12-29T19:35Z speaks: pieces 1 (keys at sign-in and in setup) and 2 (the compositor's speaker, stand-in voice) are on kit/t2603-speaks as two commits; hosted checks follow.
- 2026-12-29T20:06Z reworded: Two choices about the screen reader before anyone is signed in. **Setup and the installer.** They were to speak with words of their own, like the lock screen. We would now rather run the screen reader itself there: these are whole forms with lists and text fields, and nobody's data is on them yet. The lock screen and sign-in keep words of their own. **Sign-in after a restart.** It could remember that the reader was on. Who needs it then hears the screen at once, without looking for the key. The computer also speaks then for anybody who sits down at it, until the key is pressed. (1: The reader in setup and the installer, and sign-in remembers; 2: The reader in setup and the installer, and sign-in starts silent; 3: Words of their own in setup and the installer, and sign-in remembers; 4: Words of their own in setup and the installer, and sign-in starts silent)
- 2026-12-29T20:06Z The base's page on the voice before sign-in is read and agreed (T2650): one unit that the compositor starts with the reader and stops, playing only; the same on the installer's stick; the volume keys at these screens are ours, as nothing acts on them there today. The owner has both open choices in one question. Nothing speaks before the system has started (a recovery key at start-up); that gap is with the lead coordinator.
- 2026-12-29T20:07Z Decided by the lead coordinator: the screens before the system has started (a recovery key at start-up, the emergency text login, the stick's "cannot start") are a known gap of the first release, for after it. Written into D478, on kit/joint-76.
- 2026-12-29T20:07Z The base writes the gap into D478 itself; the text on kit/joint-76 is taken out again.
- 2026-12-29T20:32Z speaks: the voice's units as settled with the base are a commit on kit/t2603-speaks; hosted checks on both processors and the faults are running.
- 2026-12-29T21:04Z speaks: pieces 1 and 2 and the voice's units are on kit/t2603-speaks at 8f0a41d2f7.
  - Hosted: unit tests (751), clippy both ways, the reader, voice, lock, greeter and power steps (pixman), and the plain-build check pass on arm64 at 8f0a41d2f7 and on x86_64 at 2dcc770e5f (only checks changed since). Faults put back were each seen red. Waits for the coordinator and the two outside harnesses.
- 2026-12-29T21:05Z Pieces 1 and 2 and the voice's units are built (kit/t2603-speaks, 8f0a41d2f7): the two keys count at sign-in and setup too, and the compositor says "Screen reader on" and "off" itself where no reader runs. Read by the coordinator; both outside readings are under way. For the 77th.
- 2026-12-29T21:11Z The first outside reading is back and worth a round: the voice's worker is made simpler and stricter about what still counts as it speaks, about its limits, and about the unit it starts and stops. For the 77th.
- 2026-12-29T21:38Z The base's half is there (T2650): sound and voice at the sign-in screen and in first setup, measured with the real voice server. Its first answer takes up to 2 s, so the first sentence gets more time, and the voice stays 10 s after the reader is turned off. The desktop's half follows that in the 77th.
- 2026-12-29T21:59Z speaks: the outside readings' findings and the base's measured voice are in kit/t2603-speaks (cc1e423a1c): the voice's thread is a step function, cold start 5 s, target off 10 s after the keys. Hosted checks on both processors and the faults are running.
- 2026-12-29T22:50Z speaks: done for both readings and the base's measured voice, at the head of kit/t2603-speaks. Full list of steps green on arm64 (a6a019202f) and x86_64 (cc1e423a1c), later commits are checks and comments; each repaired check seen red. Waits for the coordinator.
- 2026-12-29T22:51Z speaks: done for both readings and the base's measured voice, at the head of kit/t2603-speaks. Full list of steps green on arm64 (a6a019202f) and x86_64 (cc1e423a1c), later commits are checks and comments; each repaired check seen red. Waits for the coordinator.
- 2026-12-29T23:00Z The voice's thread is read by the coordinator; two points go back to the agent. Then both outside harnesses read it once more, and it joins the 77th.
- 2026-12-29T23:40Z Goes into the 78th build: the 77th is closed, and the third outside reading of the voice is under way.
- 2026-12-29T23:46Z Third outside reading: both are back and agree. A sentence of an older order cannot leave, and the unsafe code is sound. Eight small points are taken, on limits, on the end of a connection and on three weak tests; the rest is judged and left. No fourth reading. For the 78th.
- 2026-12-30T00:29Z The eight points of the third reading are read by the coordinator at d274bd2d90, and right. It joins the 78th when its runs on both processors are green.
- 2026-12-30T00:29Z Voice thread, the coordinator's points and the outside readings' taken points done on kit/t2603-speaks (d274bd2d90).
  - No text leaves as a connection is dropped or for an older order; the socket unit is ordered once a sentence; nothing is ordered on the installer's stick and each new connection there has five seconds; a text without an answer is cancelled first; an answer to a request that has not left ends the connection.
  - The new checks were each seen red with the fault put in. Hosted checks of that head on both processors: running.
- 2026-12-30T00:44Z Voice: kit/t2603-speaks at d274bd2d90 is green on both processors (hosted: unit tests, clippy both ways, 28 compositor steps, plain check). Ready for the coordinator's reading of the last diff.
- 2026-12-30T00:45Z Joined into kit/joint-78. One check counted the typed letters as the last key was sent, and saw 11 of 12 on a busy machine; it waits for the last one now. The password sent was right each time.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T03:32Z On main with the desktop's 78th build (4a6fe5f21b), 2026-12-30: green in every job on both processors (kit run 52663864143, desktop run 52662798587).
- 2026-12-30T03:35Z answered: option 1 (The reader in setup and the installer, and sign-in remembers); How do other OSes manage screenready on lock screen after restart?
- 2026-12-30T03:36Z The owner, 2026-12-30, option 1: the reader itself runs in setup and the installer, and sign-in remembers that it was on. The question that came with it, how other systems do it, is answered in the thread.
  - Next: the locked screen and sign-in say what is on them (pieces 3 and 4 of the plan); sign-in remembers; the reader in setup and in the installer, with the base.

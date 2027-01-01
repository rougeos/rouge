---
id: T2455
title: Sign-in screen: Restart and Shut Down in its bar
status: done
owner: t2219-lock-works
area: kit
created: 2026-12-28
updated: 2027-01-01T04:53Z
parent: T1276
---

## Goal

At the sign-in screen nobody can restart the computer or shut it down. The bar there has no power menu, and the compositor refuses a start.

At a person's locked screen it works since T2219: the compositor asks first, and the desktop's program does it through the leave service. The sign-in screen has no desktop's program, so there is nobody to do it.

The design page wants it (`desktop/compositor/docs/proposals/lock-and-sign-in.md`, section 8). With others signed in, the sign-in screen asks for an administrator (D422).

**What the base has to give (area os)**

- The leave service answers a program of the sign-in screen. Today it answers the person at the screen alone: a session of the class `greeter` gets `NotAllowed` (`os/services/leave/src/tests.rs`, `only_the_person_at_the_screen`).
- Which program there may ask. The sign-in screen's session holds the compositor and the program that draws the screen.
- The administrator's password for a restart with others signed in: the second stage of T878. Until then the screen can only say that others are signed in.
- Whether Sleep is offered there, and by which call.

**What the desktop does (area kit)**

- The compositor's list (`desktop/compositor/src/leave.rs`) counts at the sign-in screen too, with its question and its sentences.
- The bar has the menu there, and Tab reaches it. Today Tab opens no bar at the sign-in screen.
- No name of a person in a sentence, but where D422 has the question name who is signed in.

## Done when

- [x] At the sign-in screen the bar has Restart and Shut Down, by the pointer and by the keys
- [x] They go by the leave service, which answers the sign-in screen and nobody else more than today
- [x] With others signed in it asks for an administrator (D422), or says that others are signed in until that is built
- [x] Each has a line in the check, seen to fail once

## Log

- 2026-12-28T19:44Z The base's part is placed: with the second stage of T878 (an administrator's password in the leave service), which starts once several people signed in at once (T1940) is on main.
- 2026-12-28T21:40Z Read on today's main, before building: the leave service still answers the person at the screen alone, so a menu at the sign-in screen would offer two things that always fail. The desktop's half waits for the base's (second stage of T878, after T1940).
- 2026-12-28T21:40Z blocked: The base's part: its service answers only the person at the screen, and the sign-in screen asks before there is one. It is placed with T878's second stage, after T1940. A menu that always fails is not shown.
- 2026-12-28T21:40Z The base would let these two in earlier, on their own: its service answers the sign-in screen's own user for the two orders while that screen is in front, and asks for an administrator where somebody else is signed in. At the earliest with the twenty-fourth image. The words of the interface come first.
- 2026-12-29T00:31Z The base's words for Restart and Shut Down on the sign-in screen are written and with the desktop's coordinator.
  - First step: both work while nobody is signed in, and with somebody signed in the screen says who it is. The administrator's password there is a second step.
- 2026-12-29T00:32Z assigned: t2219-lock-works
- 2026-12-29T00:32Z The base's words are agreed on both sides (step A: the leave service answers the sign-in screen while it is in front and nobody is signed in; with somebody signed in the screen says who). The base builds step A for its twenty-fourth, the desktop's half is for the sixty-ninth. The administrator's question there is step B, later.
- 2026-12-29T00:32Z The desktop's coordinator agrees to the words. The base's first step is being built, for the twenty-fourth joint branch; the desktop's half comes with its sixty-ninth version.
- 2026-12-29T01:00Z started: Begun on kit/t2455-sign-in-power, cut from kit/t2485-lock 15cca12a9a. The base's words (step A) are agreed.
- 2026-12-29T01:03Z Plan, on kit/t2455-sign-in-power. One piece, as neither half shows anything without the other.
  - **The compositor calls the leave service.** `leave.rs` keeps the list, the question and the presses. At the sign-in screen an order goes to the service on a connection of its own, read in the loop as the account service's is: `Prepare`, then after `ready` the call.
  - **Who may press.** Restart and Shut Down alone, while no password is checked, no sign-in goes on, no session is opened and nobody else is asked for. It is looked at again at `ready`, before the call is sent. A sign-in that begins before that takes the order back.
  - **Once the call is sent** the screen takes no input, until the service says that it does not happen. At `begun` the field, the people and the bar go, and it says "Restarting…".
  - **What comes back.** Somebody signed in: their names, by the screen's own list, and "somebody else" for one who is not in it. Something the system has to finish: a sentence with no name. Any other error, a silence or a connection that ends: one sentence that it did not happen.
  - **The bar** gets the menu by the same pieces as at the lock, with two entries. Tab reaches it.
  - **Checks:** a step with a leave service of its own beside the sign-in screen's accounts, and lines in `sign-in` for the menu, the names and the keys. Each line is seen to fail once.
- 2026-12-29T01:04Z The service's side is read and on its branch: the sign-in screen may restart and shut down while it is in front and nobody is signed in, and it cannot sign anybody out. Next: both outside readers, and a first run on an image with the twenty-fourth joint branch.
- 2026-12-29T01:16Z Both outside readings of the change are in and judged: nothing stops it.
  - A restart while somebody is just signing in or out is safe already: the account service finishes or refuses what is under way, and closes every folder before the computer stops. Its page will say so.
  - Three small repairs and some corrected sentences follow as one more commit.
- 2026-12-29T01:30Z Both halves are written on kit/t2455-sign-in-power (0d8b0fb3ae), not handed in yet.
  - The compositor asks the leave service itself: Prepare after the person's yes, then the call on the same connection. Nothing is started while a password is out.
  - The sign-in screen's bar has Restart and Shut Down, reached with Tab. The plain tests are green on the Mac, and eight faults in the program were each seen there.
  - The first Linux runs go: the compositor's steps and the sign-in screen's part.
- 2026-12-29T01:56Z kit/joint-68 is merged, with the question for an administrator (T2380). The new step sign_in_power is green on arm64.
  - Ten faults in the compositor were each seen at their line so far, and eight in the program. The runs on both processors go.
- 2026-12-29T02:14Z Green on an image (part O, run 52425304495): the service's stop waits for a sign-in that is opening its folder and closes it, and a sign-in that waits its turn opens nothing. The same rows without the repair come next, to see them red.
- 2026-12-29T02:18Z Ready for both outside readings at 4eeb53eae6, which holds kit/joint-68.
  - The compositor's steps are green on both processors, the new one sign_in_power with 19 lines. The program's parts are green on both.
  - 17 faults in the compositor and 8 in the program were each seen at their line.
  - Not proven: nothing has spoken with the real leave service on an image yet.
- 2026-12-29T02:20Z Both outside readings have begun, on branch head 4eeb53eae6.
- 2026-12-29T02:27Z Both outside readings are received and judged. Six small repairs go in before it lands; no third reading.
- 2026-12-29T02:35Z Both outside readings received and judged by the coordinator; one round, on the branch now. Its checks run on both processors.
- 2026-12-29T02:37Z Leave service: review points repaired, one commit on base/greeter-leave (local). Its tests: 46 passed; each new rule seen red without it. LV2's calls at the sign-in screen are changed with it and have not run on an image yet.
  - O37's red side: its image is being built (run 52434382649); part O follows on it.
- 2026-12-29T03:11Z The image without the repair is built (52434382649). Part O runs on it now (52438909049): O35 and O37 are expected red, O34 not.
- 2026-12-29T04:28Z Test O37 was green with the planted fault, and now is not: one commit on base/greeter-leave (local), the test alone.
  - The image had the fault. The stop gives any request 2 s for its answer, and a sign-in that is opening its folder ends by itself then; let go after 1 s, the test could not tell that from the wait for the account's lock.
  - Held for 5 s: passes without the fault, fails with it. Tried in a virtual machine with both services; not yet on an image of CI's.
  - Harness tests and check-sources pass.
- 2026-12-29T04:28Z Why test O37 stayed green on the image with a planted fault: the service's stop gives every request under way 2 s, and the test let go after 1 s, so it passed either way. The wait it judges is needed, and is in the service.
  - 9fb884a33d holds the sign-in for 5 s. In a virtual machine the new test fails with the fault and passes without it. It runs now on the image with the fault, where only O37 may be red.
- 2026-12-29T04:39Z Handed in for the desktop's 69th build: kit/t2455-sign-in-power, 21a6f8eaee, on the joint tree fd9437f7bd.
  - Green on that head on both processors: the compositor's steps with 1212 lines (gh-52447600410, gh-52447616642), the program's parts with 85 (gh-52447632765, gh-52447649205), types and unit tests.
  - Each of the 26 faults of the compositor's steps was seen red at its line, and so were those of the program.
  - The two red runs before were one German sentence, which spoke to the person with Sie; it is repaired.
  - Not proven: nothing has spoken with the real leave service on an image yet. That service's half is on base/greeter-leave.
  - The items are ticked when it is on main. The leave service that asks for an administrator is T2532.
- 2026-12-29T04:39Z Read by the coordinator and joined into the desktop's 69th build. Green on both processors: 1212 lines of the compositor, 85 of the sign-in and lock program.
- 2026-12-29T05:15Z Test O37 was run against a planted fault (run 52448972746): it is red, as it has to be. The only other red row, the slow requests of the same part, names the same sign-in that O37 holds.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T08:51Z checked: At the sign-in screen the bar has Restart and Shut Down, by the pointer and by the keys
- 2026-12-29T08:51Z checked: They go by the leave service, which answers the sign-in screen and nobody else more than today
- 2026-12-29T08:51Z checked: With others signed in it asks for an administrator (D422), or says that others are signed in until that is built
- 2026-12-29T08:51Z checked: Each has a line in the check, seen to fail once
- 2026-12-29T08:51Z On main with image 24, the desktop's part with image 25. Left before this is closed: once by hand on the test computer, with image 25.
- 2026-12-30T14:39Z done
- 2027-01-01T04:53Z Coordinator: the check of a sign-in that ends a prepared restart was red once (x86_64, desktop run 53088269317). The fault was the check's, not the desktop's.
  - The desktop tells its screen that the password is looked at, and a moment later that the restart is over. The check looked once, between the two.
  - Proof, run gh-53089690909: with 60 ms put between the two, the old check is red 3 of 3 with the same words and the repaired one green 3 of 3. With the restart really not ended, the repaired check is red. Repaired on kit/joint-89b.

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). Seen on the test PC: Sleep, Restart and Shut Down are in the bar's menu.

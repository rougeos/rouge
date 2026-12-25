---
id: T1360
title: Desktop: locked is a state of the compositor, with a cover of its own (step 1b)
status: done
owner: t1276-lock-signin
area: kit
created: 2026-12-24
updated: 2026-12-24T22:10Z
parent: T1276
---

## Goal

Locked becomes a state of the compositor: from the order on, nothing the person does reaches an app, and nothing of the desktop is on the screen.

This is step 1b of the page on the lock and sign-in screens (desktop/compositor/docs/proposals/lock-and-sign-in.md, section 4). It is opened and closed by the test tool only. No menu line and no key lock the screen yet, and there is no password: that is step 3.

What it holds: the four states and what each event does in them, the cover that the compositor draws by itself, the start that is always locked, and the permission by which the first start of a session may open once.

None of the five questions that wait for the owner can change it. When the screen locks by itself, how long one waits after wrong passwords, a second person's sign-in, what a locked screen shows, and how one knows the real one are all built on top of this.

## Done when

- [x] From the order to lock on, no key, pointer, touch or gesture event reaches a client, and each one's keyboard and pointer are taken from it
- [x] The move to locked ends on the compositor's own clock, whatever the clients do, and no pixel of a red window is in any frame after it
- [x] The cover is drawn by the compositor alone, on both renderers, and was shown: locked is said only after a frame with it was on the screen
- [x] Each cell of the table in the page's section 4 that has no password, sleep or lock program in it is a check of its own
- [x] Every start is locked but one: a start with the permission opens once, the permission is read and closed before any program is started, and it is refused when its time has passed
- [x] Killed while open or while locked, it comes back locked
- [x] A token from before the lock is refused, also after it
- [x] Until the unit gives a permission, a session of the test image starts open by an option, and nothing else about today's session changes

## Log

- 2026-12-24T09:22Z started
- 2026-12-24T09:31Z The design is settled against the code. The lock acts like a layer surface that holds the keyboard and is on no screen: who had the keyboard is remembered the way it is today for such a surface, and one function gives the keyboard, to nobody while locked.
  - A change from the OS side: the permission to open once is a file of systemd's (a credential), read once at the start, not an open file. Its variable is taken out of the children's environment. The page's words change with the code.
  - Told os-coordinator what stands in that file, and that the test image needs --start open in the same change as the pin.
- 2026-12-24T09:40Z The state, the cover and the permission compile; 348 unit tests pass, the lock's seven among them (hosted run gh-51557022671). Four headless steps are written: lock_table, lock_input, lock_cover (both renderers), lock_starts. They run for the first time now.
- 2026-12-24T09:47Z The four steps pass on both renderers: 107 lines, none failing (hosted run gh-51557742315).
  - Locked 1.20 to 1.36 s after the order, also over a window that has stopped answering.
  - Under the cover, 271 pictures in 1.5 s have nothing but the cover, and no frame is drawn while the window goes on committing.
  - Killed while open and while locked, it comes back locked.
  - Now 23 faults are put in one at a time, to see each check fail, and the full check runs on both architectures.
- 2026-12-24T09:50Z The password check's line (T1305) read against the page's sections 5 and 6: it fits. Found: it answers only the leader of a login session, and in today's test image that is a script, not the compositor. So step 3 needs the session's new unit (T1317, T1306) first, which the page has in step 8. For the report.
- 2026-12-24T09:58Z Tried over a real change of terminals too, on a hosted runner's virtual card, with the permission as a real credential of systemd (run gh-51559496749).
  - A first start waits behind another session with its permission, and opens as it comes to the front.
  - With another session in front it is locked, and at each of three returns the first picture on the card is the cover.
  - Behind, the permission lapses by its time and by an order to lock.
  - Two faults were put in, no lock as another session comes and a permission used while behind: both are seen.
  - One line of the trial fails by its own expectation: started in front, the card shows one black picture as the screen is set up, as today, and then the cover.
  - 17 of the 23 faults were seen by the headless steps. The other six:
  - Four showed holes in the checks: the move's limit was too wide, the padlock's size, the pointer and an app that opens were not looked at.
  - One was in a guard that nothing needs; it is gone.
  - One was in the rule that the desktop is not composed under the cover; the blurs' counter shows it now.
  - They run again.
- 2026-12-24T10:14Z The coordinator has read the state's code whole and found no way around it. Both outside readers have it now, on 3148a5246; the last full check runs beside them.
- 2026-12-24T10:21Z First outside reader on 3148a5246: seven points, no way around the lock.
  - Taken: a button let go while locked stays pressed inside the library; the opening's clock when the session comes to the front again; the pointer looked at at once as it opens; an expired permission reported as good.
  - Not taken: the padlock's picture failing to load, and two points on the headless screen's timing.
- 2026-12-24T10:23Z The coordinator and a first outside reader have read the code: no way around the lock. Repaired on their word:
  - A button held as it locks and let go under it stayed pressed for the library, so a later click held the pointer. It ends with the order now, for nobody.
  - The cover that starts again had an old clock.
  - The pointer finds its window at once as it opens.
  - A permission whose time is over is not told as one.
  - Found while looking at the keyboard the same way, and repaired:
  - A key held over the whole lock was in the next window's enter.
  - Shift pressed under the lock and let go after it stayed down for the window.
  - Each has a check. The second reader's points and the full check are to come.
- 2026-12-24T10:27Z Second outside reader: nine points, each looked up in the source by the coordinator; no way around the lock.
  - Taken: 'locked' could be said for a moment while a frame of the desktop was still on its way to the screen; the word that the session is in front comes after the card is active; a key that changes the terminal leaves no press behind.
  - The full check follows, then the twelfth build. A drag's picture, which the reader stumbled on, is T1393.
- 2026-12-24T10:29Z The second reader's three points are repaired (714a2af99); head d82ad346f.
  - Locked is no longer said while a frame of the desktop is on its way to the screen; a unit case has that order for an order to lock and for sleep.
  - On a return the lock hears that the session is in front only once the card is activated.
  - No key under the lock counts as a press, also not one that goes to another terminal.
  - The steps lock_table, lock_input and lock_starts were green on 326a8fe59, before these three (gh-51564951745), and the four new faults are each seen (gh-51564961072).
  - Running now: the full check on d82ad346f (51565708002), and the trial over a real change of terminals on the three repairs (gh-51565610152).
- 2026-12-24T10:33Z The trial over a real change of terminals is green on the three repairs (gh-51565610152, a virtual card on a hosted runner).
  - All 27 lines pass, among them three returns whose first picture on the card is the cover.
  - Its two faults are seen again: not told that another session is in front, and a start behind another session taken for one in front.
  - Its step is out of the workflow again.
- 2026-12-24T18:03Z checked: From the order to lock on, no key, pointer, touch or gesture event reaches a client, and each one's keyboard and pointer are taken from it
- 2026-12-24T18:03Z checked: The move to locked ends on the compositor's own clock, whatever the clients do, and no pixel of a red window is in any frame after it
- 2026-12-24T18:03Z checked: The cover is drawn by the compositor alone, on both renderers, and was shown: locked is said only after a frame with it was on the screen
- 2026-12-24T18:03Z checked: Each cell of the table in the page's section 4 that has no password, sleep or lock program in it is a check of its own
- 2026-12-24T18:03Z checked: Every start is locked but one: a start with the permission opens once, the permission is read and closed before any program is started, and it is refused when its time has passed
- 2026-12-24T18:03Z checked: Killed while open or while locked, it comes back locked
- 2026-12-24T18:03Z checked: A token from before the lock is refused, also after it
- 2026-12-24T18:03Z The full check is green on d82ad346f, read job by job (51565708002): arm64 and x86_64, all four parts each, no failed line.
  - 349 unit tests pass on both. lock_cover ran on both renderers; lock_table, lock_input and lock_starts on the software one.
  - Items 1 to 7 are ticked. For item 1: touch is not passed on to any program today, so there was nothing to check for it.
  - Item 8 is open: --start open is there and checked, but the test image's start line does not give it yet.
  - The line is ExecStart in os/files/test-session/leader. It has to change together with the pin that first takes this code; without it the test image starts locked, with nothing to open it.
  - Not checked: a return on which activating the card fails, and that a terminal key under the lock is not counted as a press. Both are read in the code only.
  - The branch merges into main at 0886e2d15 without a conflict. It is ready for the coordinator.
- 2026-12-24T18:41Z On main in fa0dc02e5; kit run 51640389189 on arm64 and macOS, desktop run 51640394019 on both processor types, and desktop run 51643588724 on the tree that landed, read job by job (the kit run's x86_64 jobs were still running then).
  - Open: item 8, the test image's line that starts its session open, which comes with the OS side's pin of this build.
- 2026-12-24T20:21Z blocked: the last item waits for a test image with the desktop's twelfth build or later, which starts the session with the new option; the OS side makes it (T1335)
- 2026-12-24T20:21Z Checked what landed: the compositor in fa0dc02e5 is d82ad346f and a few lines of T426, nothing else.
  - For item 8, base/desktop-pin12 (T1483) has both in one commit, b55d5b170: the pin that takes this code, and --start open in the test session's start line. On main neither is there yet, so the image is as before.
- 2026-12-24T20:21Z blocked: Item 8 waits for T1483, the image's pin of the twelfth build, to be on main with its run green.
- 2026-12-24T22:10Z checked: Until the unit gives a permission, a session of the test image starts open by an option, and nothing else about today's session changes
- 2026-12-24T22:10Z Item 8 is true: a5749c683 is on main (T1483). It pins the compositor at 443b9a1d7, which has the lock, and gives --start open in the test session's start line.
  - The image's own test G3 reads the lock's stage both ways: open with the option, locked without it.
  - The full run 51646520176 was green but for two faults of the tests' own in the graphics group; 51669225441 ran that group again with the tests repaired, and is green.
  - All eight items are ticked. Ready for the coordinator to close.
- 2026-12-24T22:10Z unblocked
- 2026-12-24T22:10Z done

## Result

The compositor holds the lock: every start is locked but the one that brings a valid permission, and while it is locked no key, pointer, touch or gesture reaches an app.

It is in the image's test build too (the twelfth joint build, a5749c683), where the image's own test finds a session locked without the opening option and open with it.

The password step comes next, with the session's own unit (T1317, T1276).

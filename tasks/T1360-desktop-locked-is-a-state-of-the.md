---
id: T1360
title: Desktop: locked is a state of the compositor, with a cover of its own (step 1b)
status: in-progress
owner: t1276-lock-signin
area: kit
created: 2026-12-24
updated: 2026-12-24T09:58Z
parent: T1276
---

## Goal

Locked becomes a state of the compositor: from the order on, nothing the person does reaches an app, and nothing of the desktop is on the screen.

This is step 1b of the page on the lock and sign-in screens (desktop/compositor/docs/proposals/lock-and-sign-in.md, section 4). It is opened and closed by the test tool only. No menu line and no key lock the screen yet, and there is no password: that is step 3.

What it holds: the four states and what each event does in them, the cover that the compositor draws by itself, the start that is always locked, and the permission by which the first start of a session may open once.

None of the five questions that wait for the owner can change it. When the screen locks by itself, how long one waits after wrong passwords, a second person's sign-in, what a locked screen shows, and how one knows the real one are all built on top of this.

## Done when

- [ ] From the order to lock on, no key, pointer, touch or gesture event reaches a client, and each one's keyboard and pointer are taken from it
- [ ] The move to locked ends on the compositor's own clock, whatever the clients do, and no pixel of a red window is in any frame after it
- [ ] The cover is drawn by the compositor alone, on both renderers, and was shown: locked is said only after a frame with it was on the screen
- [ ] Each cell of the table in the page's section 4 that has no password, sleep or lock program in it is a check of its own
- [ ] Every start is locked but one: a start with the permission opens once, the permission is read and closed before any program is started, and it is refused when its time has passed
- [ ] Killed while open or while locked, it comes back locked
- [ ] A token from before the lock is refused, also after it
- [ ] Until the unit gives a permission, a session of the test image starts open by an option, and nothing else about today's session changes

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

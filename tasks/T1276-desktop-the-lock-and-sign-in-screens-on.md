---
id: T1276
title: Desktop: the lock and sign-in screens on the real account service
status: in-progress
owner: t1276-lock-signin
area: kit
created: 2026-12-24
updated: 2026-12-24T07:41Z
---

## Goal

The lock screen's form is approved and on main (T310), over invented people. No task yet connects it to the account service, so a person cannot sign in to the desktop through it.

The service is on main and says what the screen needs (specs/26-account-service.md): the list of accounts, each one's state, the sign-in and the sign-out.

Since 3a5c63823 (T617, D404) an account's folder has a third state, closing: from the first step of a sign-out until the folder is shut. The screen may be shown as soon as the person's programs have ended, with that person as being signed out. Others can sign in meanwhile, and the same person can too and waits for the end.

The answer to the sign-out is still read when it comes, for a failure is said there and nowhere else. A state the screen does not know reads as not signed in yet and not gone either.

## Done when

- [ ] A page says which program draws the sign-in screen, how it reaches the account service, and what it never holds or writes down; both outside readers have read it before it is built.
- [ ] A person signs in, locks, unlocks and signs out on an image, with the approved screen.
- [ ] Somebody being signed out is shown so, and another person can sign in meanwhile; a sign-out that failed is said.
- [ ] The OS coordinator has agreed to the limit on password checks at the same time (T1178) that the screen works under.

## Log

- 2026-12-24T06:33Z To settle on the page, from T1262: the volume and the brightness keys go on working while the screen is locked, and their pill is drawn above the lock screen, or not. Today there is no lock screen, so nothing says so.
- 2026-12-24T07:02Z started: Design page only: desktop/compositor/docs/proposals/lock-and-sign-in.md, on kit/t1276-lock-page from 6783556a2. Reading the sources first.
- 2026-12-24T07:11Z Sources read: the account service, the session, sleep, the leave service (its branch), the compositor and the approved look.
  - One message with 23 questions and the smallest contract for checking a password sent to os-coordinator. The page is being written meanwhile.
- 2026-12-24T07:17Z The base system's coordinator answered the questions on the account service, the greeter's session, the list of accounts, sleep and the order of the steps. The answers go into the design page. Two are not settled there: how many wrong passwords bring which wait, and what a closed lid does with a monitor connected. Both are the owner's.
- 2026-12-24T07:17Z The page stands: desktop/compositor/docs/proposals/lock-and-sign-in.md on kit/t1276-lock-page at 95747177b.
  - os-coordinator answered all 23 questions and agreed to the contract. Four points that came out of the answer are sent back to them.
  - Five questions for the owner are at the end of the page. Nothing was built or run.
- 2026-12-24T07:18Z Reported to kit-coordinator: the page at 4fc530f54. Four points wait for os-coordinator's answer.
- 2026-12-24T07:21Z The design page stands: kit/t1276-lock-page, 4fc530f54. The compositor holds the lock and takes the password; a program of its own draws the screens; signing in is a session of its own. Read by the coordinator; both outside readers have it now. After them the owner's five questions, then the steps.
- 2026-12-24T07:21Z The base's side of the page is agreed, all points. Its tasks: T1305, T1306, T1307 and T1308.
- 2026-12-24T07:22Z os-coordinator agreed to the last four points; the page has them, at dd79a8f4d. Their tasks: T1305, T1306 (after the trial, step 0), T1307, T1308.
  - Waiting for the coordinator: the outside readings, the owner's questions, and whether to write the trial.
- 2026-12-24T07:25Z The coordinator accepted the page's shape. Two things to do: every compositor starts locked, with no note (section 4 is rewritten), and step 0, the trial of getting ready behind another session, as one file run by hand.
- 2026-12-24T07:32Z Both outside readings of the design page are in. Both keep its shape.
  - Taken: every start of the compositor is locked, no saved note; a full table of states and events; a late answer opens nothing; the sign-in screen stays until the desktop was really shown; plainer forms when something fails.
  - Seven points go to the OS coordinator, first among them who may ask for a password check.
- 2026-12-24T07:33Z Both outside readings came back with the coordinator's decisions on them. Order: the file of step 0 first, then the page.
- 2026-12-24T07:37Z Settled with the OS coordinator: a small program of ours starts the compositor and hands it the connection for password checks, so no other program can ask; one count for signing in and unlocking; waits run on the clock since start-up; a terminal for each session. The page takes these in after the trial's file is written.
- 2026-12-24T07:38Z Step 0's file runs on a hosted runner, on a virtual card and on the runner's own. First finding: the second compositor is ready in about 0.14 s, but its terminal comes to the front when it starts, before it is ready. Looking for who switches.
- 2026-12-24T07:41Z Step 0, the main finding, on two cards of a hosted runner with the image's own version of the seat library (0.9.3): our compositor does NOT get ready behind another session today. At its start it asks the card to test its first setting, the card refuses because the session is not in front (permission denied), and it ends. With the older library (0.8.0) it brought its own terminal to the front at the start, which hid this.

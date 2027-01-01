---
id: T3092
title: Lock screen: account switcher does not switch accounts from a locked session
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:01Z
---

## Goal

Fix the lock screen account switcher so a user can switch from a locked session to another account on the machine.

Owner (2027-01-01, live on M1 Air running Image 41 / Desktop 91): "I can't move back to account dev on [the M1 Air] because the lock screen account switcher doesn't seem to work."

Observed on live M1 Air (Image 41, 1.20270101.11307):
- Session c133 (qa, uid 1001) was active and locked on seat0 while dev (uid 1002) also existed on the machine.
- Attempting to use the account switcher on the lock screen (18:34:12–18:34:24Z) did not switch accounts or return to the greeter, and emitted zero switch/account log events from rouge-compositor or rouge-accounts.
- Terminating session c133 brought up rouge-greeter cleanly on seat0 so dev could sign in.

Investigate both the lock screen UI (kit/apps/lock / shell lock surface — whether account-switcher avatars/buttons are clickable, hit-tested, wired to switch-to-greeter or fast-user-switch) and the compositor/OS handoff (coordinating with os-coordinator if a session-switch / greeter-return call is missing or blocked on a locked session).

## Done when

- [x] Root cause of the non-working lock screen account switcher identified (UI hit-test/wiring and/or compositor/OS session-switch handoff)
- [ ] From a locked session on a machine with two accounts, using the lock screen account switcher cleanly switches to the other account (or returns to the greeter with that account selected) and unlocks/signs in
- [ ] Covered by an automated multi-account lock-screen switch test and verified on a live image

## Log

- 2027-01-01T18:36Z started
- 2027-01-01T18:36Z Cause, by reading the code and the images' files; not yet confirmed on the M1 Air.
  - Changing between two people is switched off in every image. The account service does it only with ROUGE_BETWEEN_PEOPLE=on in its unit. No file of image 41 or of image 43's commit sets it; only tests do.
  - So the service does not say that it can bring somebody else forward, and the locked screen then draws no button for somebody else (lockStatus.tsx, hasOther). That fits the empty logs: a press that is taken writes 'another person is asked for'.
  - The last OS piece (a sleep or a sign-out in the middle of a change) is built, and its log says reviewed and accepted, on base/change-ends. It is not on main: 9 commits ahead. It sets the switch for the TEST image alone. T1940's log said that it would go into image 32; it did not.
  - Not known: what the owner pressed. By the code there is no such button on that screen.
  - Needed from OS: land that branch, and switch it on in the image that the Air runs. Then Kit tries it there with two accounts, both ways
- 2027-01-01T18:37Z Confirmed on the M1 Air by the lead coordinator (image 41): the account service runs without ROUGE_BETWEEN_PEOPLE=on, so it makes no changes between people. The lead has asked OS to bring base/change-ends to main for image 44.
  - Still open: whether the owner saw a button that did nothing, or none. The lead is asking. If there was a button, there is a second fault in the locked screen, and Kit looks again
- 2027-01-01T18:37Z Owner confirmed (2027-01-01): "No switcher at all until you intervened." Matches Kit diagnosis (#21879): ROUGE_BETWEEN_PEOPLE=on is absent in rouge-accounts.service environment on Image 41 (verified live). Blocked on OS landing T1940 (base/change-ends) for Image 44, then Kit verifies live two-account switching both ways.
- 2027-01-01T18:37Z checked: Root cause of the non-working lock screen account switcher identified (UI hit-test/wiring and/or compositor/OS session-switch handoff)
- 2027-01-01T18:37Z The owner, through the lead: 'No switcher at all until you intervened.' So there is no second fault in the locked screen: it draws no button where the system makes no changes between people. Kit has nothing to build. It waits for image 44 with OS's piece (T1940), then Kit tries it with two accounts, both ways
- 2027-01-01T19:01Z OS side for image 44 is on base/switch-people (not yet pushed). What you will see once it is in:
  - On a locked screen, a round button with two people's heads beside the bar, 'Sign In as Someone Else'. It names nobody. An administrator sees it only where there is another account.
  - A press brings the sign-in screen. Click a person (or press Escape) before typing.
  - A person already signed in: 'Signed in' and 'Continue as NAME'; that brings their locked screen, and their password opens it.
  - A person not signed in: type their password there; their desktop opens. This needs about 1.5 GB of free memory beside a desktop that is open.
  - From an open desktop there is no menu row for this: Lock Screen first, then the button.
  - For Kit: (1) no way from the desktop itself, if one is wanted; (2) Shift held at sign-in no longer keeps apps from reopening with the change switched on, because the compositor knows a sign-in by the permission file alone (desktop/compositor/src/main.rs, is_sign_in), which the service no longer writes; the word 'open' should count too.
  - On the laptop a desktop begun at the sign-in screen now starts locked but for the sign-in, so the control socket no longer unlocks it.

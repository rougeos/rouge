---
id: T1776
title: Accounts: a person's own language and keyboard reach their session
status: in-progress
owner: t863-first-account
area: os
created: 2026-12-26
updated: 2026-12-29T03:31Z
blocked: Only the sign-in screen's own keyboard is left (item 2). It can be seen once that screen has a field to type in, which is the desktop's next piece of it (T1276).
parent: T863
---

## Goal

A person types with the keyboard they chose, and their apps speak the language they chose.

The first setup asks for both, and the account keeps them (T863). Nothing brings them into the person's session yet: found on 2026-12-26, when Kit saw that the desktop takes its keyboard once at its start and that nothing on the image sets it.

The rule is decided (D421): a person's own language and keyboard win, and the computer's hold where a person has none. Kit's half is that the desktop follows the computer's keyboard as it changes.

## Done when

- [x] In a session the person's own language and keyboard are in force, and the computer's where the account has none
- [ ] The sign-in screen uses the computer's
- [x] Kit has agreed how the desktop is told, and Apps what an app sees
- [x] An image test signs in a person whose keyboard and language differ from the computer's

## Log

- 2026-12-26T20:19Z Settled with Kit: the account service publishes each person's own keyboard in a small file, /run/rouge/keyboard/<uid>.json, there before the sign-in and replaced when it changes. The desktop watches it (T1774) and follows the computer's keyboard where the file is missing.
  - The language goes into the session's environment; a change holds from the next sign-in.
  - Built after T1557, which works on the same service.
- 2026-12-26T22:27Z started
- 2026-12-26T22:30Z The language has one place for every way to sign in: the user record that our service gives systemd (preferredLanguage). Tried in a container with one of our images.
  - Found: the computer's own language reaches no session today; an account without one gets the image's. Told the coordinator, and building it so that the computer's holds there (D421).
- 2026-12-26T22:35Z The coordinator's word: the person's language, else the computer's, else nothing; the account service starts after the program that checks the computer's answers; the sign-in screen gets the computer's by one line in its unit, if that holds.
- 2026-12-26T22:41Z Pushed on base/own-language (0c1b55dea, runs 52019591686 and 52019591664): the image test G25, with CA1 and G20.
  - rouge-signin tried in a container: a person's LANG reaches the session, the service manager and a text sign-in.
  - The sign-in screen's unit reads the computer's checked language from a file of its own.
  - 264 unit tests of the service and 40 of the computer's answers pass.
- 2026-12-26T22:45Z Tried in a container with the built service and the image's own systemd: own language, none with nothing chosen, none after the computer got German (no restart of the service). LANG was right each time in rouge-signin and in the service manager.
  - The unit's own restrictions were lifted there. G25 on the image is what shows that they allow it.
- 2026-12-26T22:58Z Review points repaired, on the machine only so far: the first run is still going and a push would end it.
- 2026-12-26T23:29Z The coordinator read the repairs after both outside readings (543834efd): right. The computer's language is read only for a person who has none of their own, and a keyboard file that could not be written is tried again.
  - Next: main with the seventh joint branch taken in, one full run, then the landing.
- 2026-12-26T23:57Z Run of 0c1b55dea read: a person's language and keyboard reach the session, its programs, a text sign-in and one over ssh, for both accounts. The checks that ask for the sign-in screen are red; whether the test or the screen is at fault is being settled.
- 2026-12-26T23:57Z The first run (52019591686) has ended: CA1 to CA4 and G20 passed, G25 did not.
  - In G25 LANG was right in every way into a session, for all three states. What failed is the test's own: its machine never asked for a sign-in screen, and one check read the journal wrongly. Repaired here; not yet run on an image.
  - Waiting for the seventh joint branch on main, then one full run.
- 2026-12-26T23:58Z Settled: the test, not the screen. G25's machine was never given the credential that turns the sign-in screen on in the TEST image; G20's was, and there the screen came back after each sign-out. G25 has it now (b0f471bb8), not yet run on an image.
  - That run did not check which layout a program is given: its desktop does not read a person's keyboard yet. The next run does.
- 2026-12-27T00:27Z Main with the seventh joint branch taken in (d4a90c287) and pushed: one full run, 52031399629, and the root tests, 52031399469.
  - 265 unit tests of the service and 40 of the computer's answers pass on it. The image's desktop now reads a person's keyboard, so G25 can check it.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T01:45Z Full run 52031399629 of d4a90c287: G25 passed whole, all 54 checks. Each person's language and keyboard reach their session, and the computer's where they have none.
  - One test was red, HC7: the known refusal of an eighth account from the older T1557 that this branch carries. Its repair is in base/joint-8.
- 2026-12-27T01:45Z checked: In a session the person's own language and keyboard are in force, and the computer's where the account has none
- 2026-12-27T01:45Z checked: An image test signs in a person whose keyboard and language differ from the computer's
- 2026-12-27T03:25Z blocked: The eighth joint branch on main; its full run is under way.
- 2026-12-27T03:55Z unblocked
- 2026-12-27T03:55Z On main with the eighth joint branch; the image test (G25) passes: a person's own language and keyboard reach their session, and the computer's where the account has none. Left: the sign-in screen's own keyboard seen on an image, and the apps coordinator's word on what an app sees.
- 2026-12-27T03:57Z checked: Kit has agreed how the desktop is told, and Apps what an app sees
- 2026-12-27T03:57Z Kit had agreed how the desktop is told; the apps coordinator agrees now with what an app sees: LANG from the session, the layout applied by the desktop, both falling back to the computer's settings, and no question per app.
  - Left: the sign-in screen's own keyboard, seen on an image. The test does not check it, and the desktop's sign-in screen comes with its thirty-seventh build.
- 2026-12-27T05:37Z blocked: The thirty-seventh desktop: with it the sign-in screen on an image is Kit's own, and its keyboard can be seen there (item 2). Everything else is on main.
- 2026-12-27T16:15Z blocked: Only the sign-in screen's own keyboard is left (item 2). It can be seen once that screen has a field to type in, which is the desktop's next piece of it (T1276).
- 2026-12-29T03:31Z The sign-in screen has its field for the password now, so the last item can be judged: that screen types with the computer's keyboard. It goes to whoever works on the sign-in screen's tests next.

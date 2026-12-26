---
id: T1825
title: Text field: a password that never reaches the app's own code
status: in-progress
owner: t1825-password-field
area: kit
created: 2026-12-26
updated: 2026-12-26T23:54Z
parent: T1813
---

## Goal

Settings will ask for the person's password to change it, to add or remove an account and to make a new recovery key (T1813). Today a secure field hands its text to the app's code at every key.

The setup of a new computer may do that, since it is the only program and ends right after (T1817). Settings runs for hours beside the person's other programs.

What is wanted is a field that keeps what is typed to itself. The app knows whether something was typed and says to which call it belongs, and the framework hands it to the service.

Example: a person changes their password in Settings. The page never holds the old or the new one. It learns that the change was made, or why not.

The same field serves the desktop's question for an administrator (T933), a Wi-Fi network's password, and later the setup. The new recovery key, which Settings has to show once, is part of the page's question.

It is needed before Settings can change a password. The base builds other parts first.

## Done when

- [ ] A page, read by the base's side and the apps before any code: what an app writes, where the typed text is held and when it is wiped, how it reaches a service, and what the field cannot protect from
- [ ] The field exists with a stand-in for tests; both outside readers have read it
- [ ] Settings' password page uses it, and nothing of what was typed is found in the app's own code, its log or its saved state

## Log

- 2026-12-26T23:31Z assigned: t1825-password-field
- 2026-12-26T23:31Z started: The page and small trials first, no product code. Branch kit/t1825-password-field.
- 2026-12-26T23:36Z The plan is with kit-coordinator.
  - Read: the field from the key to JavaScript, the service client, the lock's password, and the renderer's edit crates at our pin.
  - Next, one hosted job: a search of the process's memory for a typed word after the field closed, with today's field and with a rough patch that keeps the text back.
- 2026-12-26T23:46Z Trials so far, two hosted jobs, both on a rough patch or on today's field, nothing committed of either.
  - Input method (gh-52026266630, ended ok): in 3 of 3 runs an ordinary field took the input method's text, the secure field none of it, and four typed keys all arrived.
  - Memory search (gh-52026079090, ended FAILED, so not counted): its own control asked for the word in a field whose app takes every key, and such a field is empty. The control is corrected, the search now names what it cannot read and proves that it can find base64, and it runs again.
- 2026-12-26T23:54Z The page is on kit/t1825-password-field at 4ab9ea818: kit/docs/proposals/password-field.md, 150 lines. A proposal, no product code; not yet read by the base or the apps, so no Done when item is ticked.
  - Memory search, second run (gh-52026969656, ended CONTROL ok, nine runs): a word of 12 letters, counted whole or from six letters on.
  - Today's secure field, 4 of 4: 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters.
  - Kept in the native part by a rough patch, 4 of 4: 2 while open and after sending, 0 once closed, 0 later; the call held the exact word.
  - A field that asks for every key got all 12 letters, once in one run: the build needs a guard.
  - Not tried: a sending that fails, a paste, x86_64, the graphics painter, core dumps turned off by the app.

---
id: T1825
title: Text field: a password that never reaches the app's own code
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T22:54Z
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

---
id: T2458
title: Accounts: the reader has dev mode's switch, and the call that turns it on and off
status: done
owner: t2424-accounts-reset
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
parent: T2352
---

## Goal

The base's account service gets a switch for dev mode (T2352), for an administrator's own account.

The list says in that person's own row whether it is on, and that they may change it. Turning it on asks for their password; turning it off asks for nothing.

`@rouge-kit/system` reads the field and offers the two calls, so that Settings can show the switch where the service has it, and nothing where it does not. It is on `main` with the 66th build or before the base's change, whichever comes first.

## Done when

- [x] The list's reader has the field and the word, and a list without them reads as before
- [x] Turning it on and off is one call each; the password goes from the field to the service and never into the app's code
- [x] Each rule has a test, seen red once

## Log

- 2026-12-28T20:08Z started
- 2026-12-28T20:08Z Started on kit/T2458-dev-mode from kit/joint-66.
- 2026-12-28T20:19Z kit/T2458-dev-mode 11dc5465e9, pushed. Local: system, react and components 1020 pass, 53 skipped, 0 fail; tsc clean; with fe7786490's interface and examples laid over, system 509 pass, 0 fail.
  - Hosted gh-52376973545: password_calls 11 of 11 as is and with SetDevMode in the interface file; clippy kit-core clean; SetDevMode taken off the native list goes red (2 tests with it in the file, 1 without).
  - An account with no dev_mode in a list that is there has none (os-coordinator); the reader gives undefined.
- 2026-12-28T20:19Z checked: The list's reader has the field and the word, and a list without them reads as before
- 2026-12-28T20:19Z checked: Turning it on and off is one call each; the password goes from the field to the service and never into the app's code
- 2026-12-28T20:19Z checked: Each rule has a test, seen red once
- 2026-12-28T20:20Z Read by the coordinator and joined for the 66th build of the desktop. Types, and 508 tests of the system package, on the joined tree.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

The reader knows whether dev mode is on, and the call that turns it on asks for a password. An app that is still being installed shows once the base system says so.

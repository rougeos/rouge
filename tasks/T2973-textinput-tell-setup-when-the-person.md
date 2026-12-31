---
id: T2973
title: TextInput — Tell setup when the person leaves Confirm password
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T497
---

## Goal

In setup, type a password, enter a shorter confirmation and Tab or click into Computer name. Continue stays disabled without explaining why. A screen reader should announce the mismatch when you leave.

The smallest case is a SectionRow containing a secure TextInput with variant="row" and testID="setup-repeat", followed by a second row. See SetupAccount at 6884a8cfe6.

TextInput reports changes and Return. Its internal onBlur reaches the field error handler alone. Apps needs to know when to check a short confirmation without interrupting someone who is still typing.

## Done when

- [x] Give an app a supported way to tell when the field loses focus, without handing it the text.
- [x] Check Tab and a click into another field on a secure row. Keep the field’s own error handling and Return behavior intact. Tell Apps which revision to use.

## Log

- 2026-12-31T17:41Z Taken on for build 88, on kit/t2973-field-left: the field calls onLeave, with nothing in it, when the person goes on to something else in the window. An agent starts now.
- 2026-12-31T17:41Z assigned: kit-coordinator
- 2026-12-31T17:42Z started
- 2026-12-31T17:42Z Kit agent started on kit/t2973-field-left: adding onLeave to TextInput and PasswordInput. Read of the renderer: a field's blur is about keyboard focus inside the window, so a window behind should not send it; removal, disabling, the field's menu and closing are to be measured.
- 2026-12-31T17:44Z Committed ad3fc172da on kit/t2973-field-left: onLeave on TextInput and PasswordInput, a check of it in the row-field part, and its change note. Hosted trials running: gh-53010728740 (arm64), gh-53010766115 (x86_64).
- 2026-12-31T17:53Z First arm64 trial (gh-53010728740): tsc, package tests and field-reason pass; two new checks were wrong: Escape in a field with no onCancel does take the keyboard out (now counted as leaving), and the window-behind proof did not work (now asked of the compositor). New head e30d6d5a68, trials rerunning.
- 2026-12-31T18:08Z Done on kit/t2973-field-left at e30d6d5a68, ready for review. arm64 (gh-53012004059) and x86_64 (gh-53012025804) pass: types, package tests, the field-reason and row-field parts; the new checks go red with the call taken out, and the rest go red with calls put in where none belong. Note for Apps: a reason set in onLeave is not said aloud by the field, which has lost the keyboard by then; setup needs native.say for the screen reader announcement. Apps still to be told the revision once it is on main.
- 2026-12-31T18:08Z checked: Give an app a supported way to tell when the field loses focus, without handing it the text.
- 2026-12-31T18:10Z Read by the coordinator, accepted and joined into build 87 on the Mac (83ec9fe86e), from e30d6d5a68. onLeave on TextInput and PasswordInput is given nothing. Tab, a click elsewhere and an Escape the field does not keep call it once; typing, Return and a window that goes behind do not.
  - Green on arm64 and x86_64 (hosted 53012004059, 53012025804). Not looked at on macOS.
- 2026-12-31T18:16Z checked: Check Tab and a click into another field on a secure row. Keep the field’s own error handling and Return behavior intact. Tell Apps which revision to use.
- 2026-12-31T18:16Z Used by setup at 00dbc91619, joined into build 87. On arm64 the reader's bus had one announcement of the mismatch for Tab and one for a click elsewhere, none while typing (Apps, 53014963749). Closed when 87 is on main.
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
A field tells the app that the person left it, by Tab, a click elsewhere or a closed window, without its text. Not looked at on macOS.

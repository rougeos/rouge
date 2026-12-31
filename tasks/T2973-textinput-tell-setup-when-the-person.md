---
id: T2973
title: TextInput — Tell setup when the person leaves Confirm password
status: queued
owner: unassigned
area: kit
created: 2026-12-31
updated: 2026-12-31T17:40Z
parent: T497
---

## Goal

In setup, type a password, enter a shorter confirmation and Tab or click into Computer name. Continue stays disabled without explaining why. A screen reader should announce the mismatch when you leave.

The smallest case is a SectionRow containing a secure TextInput with variant="row" and testID="setup-repeat", followed by a second row. See SetupAccount at 6884a8cfe6.

TextInput reports changes and Return. Its internal onBlur reaches the field error handler alone. Apps needs to know when to check a short confirmation without interrupting someone who is still typing.

## Done when

- [ ] Give an app a supported way to tell when the field loses focus, without handing it the text.
- [ ] Check Tab and a click into another field on a secure row. Keep the field’s own error handling and Return behavior intact. Tell Apps which revision to use.

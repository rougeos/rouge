---
id: T2510
title: Text: an English date with a year keeps its comma
status: done
owner: t160-cursors
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
---

## Goal

The localization package takes every comma out of an English date. That is meant for the menu bar's "Thu Jan 15", and for a date with a year it is wrong: "December 23 2026" is no English.

Seen on 2026-12-29 in the sentence for a changed password (T2499), and it is so in the App Store's test date too.

The rule is `asOurs` in `kit/packages/intl/src/dates.ts`; the README's "Dates and times" states it.

## Done when

- [x] A date with a year reads "December 23, 2026" and "Dec 23, 2026" in American English, and one without a year has no comma, as today
- [x] The same in British English, German, French and the other languages of the first release is as each language writes it, in the package's tests
- [x] The places that show a year are looked at in a picture: the App Store's test date and the sentence for a changed password

## Log

- 2026-12-29T01:59Z started
- 2026-12-29T02:01Z asOurs keeps the comma before a year in American English (kit/t2510-date-comma 9304795735); intl tests 66/0 on the Mac, the App Store's test updated to "Jan 1, 2026", change note written. Types, both packages' tests and the two pictures run as hosted job gh-52429719538.
- 2026-12-29T02:06Z Hosted job gh-52429719538 (arm64) passed: types, intl 66/0, App Store 263/0. Looked at both pictures: the App Store's test reads "Dec 23, 2026", the changed-password sentence "on January 28, 2026." (drawn from T2499's branch with this rule, the canvas clock set a year on; not merged).
- 2026-12-29T02:06Z checked: A date with a year reads "December 23, 2026" and "Dec 23, 2026" in American English, and one without a year has no comma, as today
- 2026-12-29T02:06Z checked: The same in British English, German, French and the other languages of the first release is as each language writes it, in the package's tests
- 2026-12-29T02:06Z checked: The places that show a year are looked at in a picture: the App Store's test date and the sentence for a changed password
- 2026-12-29T02:07Z blocked: Done and read by the coordinator; waits for the desktop's 69th build.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

A date with a year is written as each language writes it. On main in 74d797e860.

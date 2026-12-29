---
id: T2483
title: A person's initials are letters, not brackets
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

On the image, the sign-in screen draws the name "Developer (TEST/dev image)" with the letters "D(".

A person whose name is written with a bracket or a quote, such as Maria (Mia) Rossi, would see the same.

## Done when

- [x] A name with a bracket, a quote, a slash or a dash gives the letters of its words: "Developer (TEST/dev image)" is not "D("
- [x] Names in other alphabets, with one word, with an emoji or with no letter at all are drawn sensibly, each with a line in the test
- [x] Every place that draws a person's letters uses the one rule

## Log

- 2026-12-28T21:34Z started
- 2026-12-28T21:36Z Rule written: initialsOf in kit/packages/components (lock-look's picture and the Messages prototype use it; asides in brackets or double quotes are passed over; no letter gives the first emoji, else a person's outline). Head 098590825f on kit/t2483-initials, one commit over kit/joint-67. Node tests of the rule pass on the Mac; types, the suite and a picture run in gh-52390729033.
- 2026-12-28T22:00Z Done on my side: kit/t2483-initials 4fd02c488f (two commits over kit/joint-67). Full suite 3546 pass, 0 fail, 7 skipped in gh-52390729033 (098590825f); types, the initials, structure and Messages tests pass in gh-52392972431 (4fd02c488f); picture of 13 names looked at. Devanagari draws as missing glyphs, the name too, on the runner: a font, not the rule.
- 2026-12-28T22:00Z checked: A name with a bracket, a quote, a slash or a dash gives the letters of its words: "Developer (TEST/dev image)" is not "D("
- 2026-12-28T22:00Z checked: Names in other alphabets, with one word, with an emoji or with no letter at all are drawn sensibly, each with a line in the test
- 2026-12-28T22:00Z checked: Every place that draws a person's letters uses the one rule
- 2026-12-28T22:01Z On the tree of the 67th build (4fd02c488f). The picture was looked at: letters for each name, an emoji for a name of emoji only, a person's outline for a name with nothing to draw.
  - The empty boxes for a Hindi name are the test machine's: the image has the Noto fonts for that script.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). One rule for a person's initials, for names with brackets, quotes and other alphabets.

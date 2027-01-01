---
id: T2978
title: Menu bar: for a moment a screen reader finds no menu between two titles
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T22:48Z
parent: T2931
---

## Goal

Going along the menu bar, the old menu leaves the accessibility tree before the new one is in it. Seen in up to 11 of 200 slow switches on x86_64 (T2931), where every drawn frame had a menu.

What is drawn is repaired in desktop build 88. The tree is not: the check of T2931 ignores these empty reads.

Not known: whether a person who listens notices it.

## Done when

- [ ] Known: whether a screen reader says or loses anything in that moment, tried with ours
- [ ] If it does, the accessibility tree goes from one menu to the next in one step, with a check that is red without it

---
id: T2860
title: Web view: a held key's repeats are told to a page as repeats
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T04:28Z
---

## Goal

In a web page over the real engine, a key held down arrives as one new press after another: the page's `event.repeat` is false for each. A page that acts once a press (a game, a shortcut) acts again and again. Seen while T2852 was checked.

## Done when

- [ ] A held key's repeats have `event.repeat` true in a page, and its first press has not, by the check over the real engine (packages/web/test/web_keys.py --real) on both processors
- [ ] Text still repeats in a page's field while a letter is held

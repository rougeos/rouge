---
id: T2236
title: Text: Korean lines break at spaces, not inside a word
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:49Z
parent: T165
---

## Goal

In Korean a line breaks in the middle of a word: the text engine may break between any two syllables, as in Chinese. Korean writes spaces between words, and other systems break there where they can.

Seen in the desktop's notifications (T2209): "최근 작 / 업을 확인하세요".

The rule for a text in Korean: break at spaces; inside a word only where the word alone is wider than the line.

## Done when

- [ ] A Korean text breaks at its spaces, in a label, a paragraph and a text area; a word wider than the line still breaks
- [ ] Chinese and Japanese break as today, also in a text that mixes them with Korean
- [ ] Pictures of the desktop's notices and Files in Korean, before and after, and a check seen red without it

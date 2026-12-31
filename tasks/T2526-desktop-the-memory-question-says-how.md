---
id: T2526
title: Desktop: the memory question says how much other people's apps hold
status: queued
owner: t2200-system-menu
area: kit
created: 2026-12-29
updated: 2026-12-29T03:19Z
parent: T2487
---

## Goal

The question when memory runs out has one line for what other people who are signed in have open, with a size.

Tab goes to the Force Quit buttons and Resume only, so somebody with a screen reader hears that line only by browsing. Where the others hold the most, they hear a list of their own small apps, and not why quitting them may not help.

Found by t2315-between-people while reading T2487 (2026-12-29). Their proposal: say it in the dialog's description, where the others hold more than the person's own apps.

Not decided: whether the sentence is also shown, or only said. Shown, it repeats the line below it and changes a look that the owner has not seen yet. The words need translations.

## Done when

- [ ] Where other people's apps hold more than the person's own, a screen reader says so as the question comes, with nobody browsing for it
- [ ] Heard with Orca, and the check is red without it

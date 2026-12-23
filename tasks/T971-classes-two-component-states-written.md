---
id: T971
title: Classes: two component states written together are never drawn
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

Two component states written together in one class, such as `open:selected:bg-black`, compile and are never drawn.

Found by T679's work on classes that do nothing: an author writes the class, the build accepts it, and nothing on the screen says that it is ignored.

## Done when

- [ ] Two states of a component written together either draw when both hold, or fail the build with a message that says what to write instead
- [ ] The classes of the library and of our apps that are written this way today are found, and each is right on the screen
- [ ] A check holds it, seen to fail without the change
- [ ] The rule is in packages/style/README.md, and changes.md tells the apps' authors

## Log

- 2026-12-23T19:34Z started

---
id: T975
title: Framework: a prop that cannot be read costs only itself
status: queued
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T18:53Z
---

## Goal

One prop that the native module cannot decode costs only itself, and not all the other props of its element.

Today `Tree::decode` drops every prop of an element when one value in it cannot be read: a newer app on an older framework then draws an empty element. Found while the interface's number was designed (T427).

## Done when

- [ ] An element with one value the module cannot read keeps all its other props, shown by a test for a plain, a style and a template prop.
- [ ] The app's log names the prop and the element's kind once, in development and in a release.
- [ ] The ordinary path costs nothing more: the same bench of 12,000 rows before and after.
- [ ] Checked by the coordinator and on main.

---
id: T700
title: Style: a gradient's stop position in another variant than its direction is dropped silently
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T09:21Z
---

## Goal

A gradient's stop position works wherever it is written, or the build says that it does not.

Found on 2026-12-23 while measuring gradients (T684). A stop position such as from-50% or via-45% has no effect when it is written in one variant of a style and the gradient's direction in another. The gradient is drawn with its stops at the ends, and the build says nothing.

The style package promises the opposite: a class that cannot be drawn exactly is a build error that names the class, the file and the line.

## Done when

- [ ] A position in one variant and the direction in another draw as one gradient, as the same classes in one place do; if that cannot be done, a build error names the class, file and line
- [ ] A test for each of from, via and to, seen to fail first, in TSX and in Rust
- [ ] Every gradient in the library, the canvas and the apps read for a position that has had no effect until now: what changes in a picture is looked at

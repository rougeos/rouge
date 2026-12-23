---
id: T700
title: Style: a gradient's stop position in another variant than its direction is dropped silently
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

A gradient's stop position works wherever it is written, or the build says that it does not.

Found on 2026-12-23 while measuring gradients (T684). A stop position such as from-50% or via-45% has no effect when it is written in one variant of a style and the gradient's direction in another. The gradient is drawn with its stops at the ends, and the build says nothing.

The style package promises the opposite: a class that cannot be drawn exactly is a build error that names the class, the file and the line.

## Done when

- [x] A position in one variant and the direction in another draw as one gradient, as the same classes in one place do; if that cannot be done, a build error names the class, file and line
- [x] A test for each of from, via and to, seen to fail first, in TSX and in Rust
- [x] Every gradient in the library, the canvas and the apps read for a position that has had no effect until now: what changes in a picture is looked at

## Log

- 2026-12-23T17:18Z assigned: t451-window-align
- 2026-12-23T17:19Z started
- 2026-12-23T17:32Z One fix with T679, on kit/t679-style-drops.
  - Under CSS variants (dark:, md:, a state) a position and its gradient draw as one, for from, via and to.
  - In two variants of one component they cannot (each is compiled apart and laid over the other when the app runs): the build now names the class, the file and the line. The check let it pass when any other variant would have used it.
  - Read: no gradient in the library, the canvas or the apps writes a stop's position as a class, so no picture changes.
- 2026-12-23T18:22Z checked: A position in one variant and the direction in another draw as one gradient, as the same classes in one place do; if that cannot be done, a build error names the class, file and line
- 2026-12-23T18:22Z checked: A test for each of from, via and to, seen to fail first, in TSX and in Rust
- 2026-12-23T18:22Z checked: Every gradient in the library, the canvas and the apps read for a position that has had no effect until now: what changes in a picture is looked at
- 2026-12-23T18:22Z The new tests were run on the resolver as it was before (gh-51405254925): six of the seven fail there, and the gradient's fails for each of from, via and to by itself. The seventh is an older test. The same three positions are dropped by the old TypeScript resolver too.
  - The third item needed no picture looked at: no gradient anywhere writes a stop's position as a class, and every compiled style of the 375 modules is the same before and after.
- 2026-12-23T19:34Z done

## Result

On main in d0eaac6e7; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).

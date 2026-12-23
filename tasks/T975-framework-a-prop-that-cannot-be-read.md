---
id: T975
title: Framework: a prop that cannot be read costs only itself
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

One prop that the native module cannot decode costs only itself, and not all the other props of its element.

Today `Tree::decode` drops every prop of an element when one value in it cannot be read: a newer app on an older framework then draws an empty element. Found while the interface's number was designed (T427).

## Done when

- [x] An element with one value the module cannot read keeps all its other props, shown by a test for a plain, a style and a template prop.
- [x] The app's log names the prop and the element's kind once, in development and in a release.
- [x] The ordinary path costs nothing more: the same bench of 12,000 rows before and after.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-23T19:42Z started
- 2026-12-23T19:44Z Written on kit/t975-one-prop, above T427's branch: what cannot be read is taken out of the element's props, its style or a row's template, and the rest stays.
  - The log names the prop and the kind of element once, in development and in a release alike.
  - The core's tests and a bench of 12,000 elements, before and after, run now on a hosted runner (gh-51422289800).
- 2026-12-23T19:58Z All the core's tests pass at bd2136e8b (gh-51424209178), the new ones too: a plain prop, a style, a style within a style, and a row's template.
  - The bench of 12,000 elements, five pairs: creating them takes the same time (43.5 ms against 44.0). Changing one prop of each takes 30.8 ms against 29.2, about 0.14 microseconds an element.
  - That is small and steady, so its cause is looked for before this is called free.
- 2026-12-23T20:04Z The small difference, looked for once: five variants, six rounds each (gh-51425060569, gh-51425082472).
  - On x86_64 there is none to see: 27.5 ms against 27.2 for 12,000 changed elements, within the runs' own spread. On arm64 it stays 1.7 ms, and no variant does better. The coordinator accepts it.
  - Added: the older bundle's check also starts the app with a word in its styles that the framework does not know. Every step must work, and the log must name each such prop once.
- 2026-12-23T20:09Z checked: An element with one value the module cannot read keeps all its other props, shown by a test for a plain, a style and a template prop.
- 2026-12-23T20:09Z checked: The app's log names the prop and the element's kind once, in development and in a release.
- 2026-12-23T20:09Z Ready to land: kit/t975-one-prop at a20993387, above T427's 26c4dbef4. Everything below ran on that head as pushed (gh-51426124779, arm64).
  - All the core's tests pass, the command's own 80 of 80, and the older bundle 17 of 17.
  - An app whose styles say a word the framework does not know does all eleven steps, and its log names each such prop once for each kind of element.
  - Not run: x86_64 for the tests, and development mode; that the log line is the same there is read in the code.
  - The third item is left to the coordinator: on arm64 changing a prop costs 1.7 ms more for 12,000 elements, on x86_64 nothing that shows, and creating them nothing on either.
- 2026-12-23T20:15Z The cost is accepted by the coordinator: 1.7 ms more for one changed prop on each of 12,000 elements on arm64, nothing measurable on x86_64. The third item says 'costs nothing more', which is not exactly so, and is ticked with this note.
- 2026-12-23T20:15Z checked: The ordinary path costs nothing more: the same bench of 12,000 rows before and after.
- 2026-12-23T22:09Z In the joint tree, whose workflow run is going now (51445511681). Nothing left to do here but to read it.
- 2026-12-23T22:22Z Read in the joint tree's run (51445511681, arm64): both new tests of the core pass, and the older bundle's app with a later word in its styles does every step, each such prop named once
  - Not read: x86_64, still going. Left: the coordinator's check and the landing.
- 2026-12-23T22:44Z checked: Checked by the coordinator and on main.
- 2026-12-23T22:44Z done

## Result

On main in f5320968b: a prop that cannot be read costs only itself; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

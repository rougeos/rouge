---
id: T971
title: Classes: two component states written together are never drawn
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Two component states written together in one class, such as `open:selected:bg-black`, compile and are never drawn.

Found by T679's work on classes that do nothing: an author writes the class, the build accepts it, and nothing on the screen says that it is ignored.

## Done when

- [x] Two states of a component written together either draw when both hold, or fail the build with a message that says what to write instead
- [x] The classes of the library and of our apps that are written this way today are found, and each is right on the screen
- [x] A check holds it, seen to fail without the change
- [x] The rule is in packages/style/README.md, and changes.md tells the apps' authors

## Log

- 2026-12-23T19:34Z started
- 2026-12-23T19:36Z Shown on the core as it is: Style::resolve merges the part of each state that holds, and never looks at a state's part inside another's. The class gave selected.open, which nothing read.
  - Drawn, and not refused: kit/t971-states, 78 lines with their tests and pages. The core merges the inner part right after the outer one, so open:selected: lies over open: and selected: alone and under the states above them, as in Tailwind's CSS.
  - Why not an error, which I leaned to first: the fix in the core is six lines, it is what CSS does, and a class of two states has no other short way to be written.
  - With it, classes that make one thing may be under two states too (ring-red-500 open:ring-2 selected:ring-blue-500), which T679 had to refuse.
  - Read: nothing in kit/ or apps/ writes two states together today. A hosted trial with the faults is running.
- 2026-12-23T19:41Z checked: Two states of a component written together either draw when both hold, or fail the build with a message that says what to write instead
- 2026-12-23T19:41Z checked: The classes of the library and of our apps that are written this way today are found, and each is right on the screen
- 2026-12-23T19:41Z checked: A check holds it, seen to fail without the change
- 2026-12-23T19:41Z checked: The rule is in packages/style/README.md, and changes.md tells the apps' authors
- 2026-12-23T19:41Z Read, gh-51420537563: the tests of the core, the resolver and the macro pass, and the resolvers agree on 831 class lines and 81 components. Three faults are each found; one of them is the core as it was, where the new test of the core and the macro's (class to color) both fail.
  - The coordinator agreed to draw it (message 7915) and asked for the order: the pair wins over either state alone, wherever each is written, and a later state wins over the pair. It is on the README's list of variants and in the tests, in b53d4c039, for the fifth joint tree. The same trial runs on that head (gh-51421609109).
- 2026-12-23T19:46Z gh-51421609109 on b53d4c039 passes whole, and the three faults are each found there too. What is left is the landing, with the fifth joint tree and its full run.
- 2026-12-23T21:26Z Nothing left to build here. The work (b53d4c039) is merged in the joint tree kit/joint-e0 at 18a04cf11 and not yet on main. It waits for that tree's full run, whose lines on this task I read when the coordinator names the run.
- 2026-12-23T22:44Z done

## Result

On main in 7b948f3fe: two states of a control together have a look; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

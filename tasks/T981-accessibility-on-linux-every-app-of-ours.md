---
id: T981
title: Accessibility: on Linux every app of ours is an application named node
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

On Linux, a screen reader sees each app of ours as an application named "node", with the window, rightly named, inside it.

The renderer names the application after the program file, and every app of ours is started by the same program. It should have the name the app declares (`kit.name`), as its window has.

Found while checking the window names (T376): the stored trees in `kit/tests/data/a11y/` start with `name="node"`.

The name is given inside the renderer, so this is a patch for our fork, handed over under `kit/patches/rune/proposed/`.

## Done when

- [x] On Linux the application object above an app's window has the name the app declares, read over AT-SPI in two apps
- [x] The patch is in kit/patches/rune/proposed/ with its note, made from the fork's current head, and checked in a build with it
- [x] The stored accessibility trees have the new name
- [x] What macOS gives as the application's name is read and written down

## Log

- 2026-12-23T19:05Z started
- 2026-12-23T19:05Z By reading: the renderer's Linux accessibility layer takes the application's name from the program file (current_exe). The plan: a name the app can set, beside the application id it can set already; our backend gives it the declared name.
- 2026-12-23T19:07Z Written, on kit/t981-app-name, made from kit/base-d3 with T376's check picked onto it; a hosted job builds the module with the patch and runs the checks.
  - The patch adds one function to the renderer's Linux accessibility layer: the name of the application, set before its first window. Our backend gives it the name the window has.
  - Our half compiles only with the patch, so the two land together.
  - macOS: the application's name there is the system's, taken from the program or its bundle. The check puts it in its line without judging it, so that the macOS step shows what it is.
- 2026-12-23T19:21Z Built with the renderer's patch and read on Linux arm64 (gh-51414730298), three runs of three.
  - description.window-name: in two apps the application has the declared name, as its window has.
  - assistive: both stored trees match with the new name, 114 and 312 objects, no other line changed; the action, the value and the focus move pass.
  - Not seen yet: the conformance group's stored tree. Its script compiles a tool of its own at the pinned renderer, where our half does not compile. It runs again without that tool (the group does not use it).
- 2026-12-23T19:30Z The rest of the reading with the patch, Linux arm64 (gh-51417731597): the conformance group's stored tree matches with the new name (43 objects), and the Tasks app's 118 checks pass.
  - Ready for the coordinator: 25b897aad on kit/t981-app-name. It waits for the pin after tree D's, as our half compiles only with the patch.
  - Open: what macOS gives as the application's name. The check prints it in the macOS step's line, once this is in a run there.
- 2026-12-23T19:30Z checked: On Linux the application object above an app's window has the name the app declares, read over AT-SPI in two apps
- 2026-12-23T19:30Z checked: The patch is in kit/patches/rune/proposed/ with its note, made from the fork's current head, and checked in a build with it
- 2026-12-23T19:30Z checked: The stored accessibility trees have the new name
- 2026-12-23T20:09Z A first sight of macOS, from tree D's run (51420238207): among the names read from outside there is one "node", with the app declared as Descriptions. That run's line does not say which object has it. This task's own line gives the application's name apart, and settles it in the run of the tree that takes it.
- 2026-12-23T20:10Z On the main of tree D (8297f3d5e) with the two tasks beside it, as `kit/t996-on-d` at dcd3b4fa9: T984's commit met two changes there, and is settled by hand (an act on a popup now names its surface, T808; and the list of changes). T981's and T996's own changes are the same. A hosted job runs all three (gh-51427374754).
- 2026-12-23T20:30Z On the new main with all three together (kit/t996-on-d, dcd3b4fa9, both renderer patches; hosted run gh-51427374754, arm64): description twice, assistive twice (stored trees 114 and 312 match), lock-screen (39 and the 2 about the dots), prototypes (288), shell, shell-inspect and several-surfaces pass; no FAIL.
  - Not judged there for want of our compositor: overlay-surfaces and several-surfaces' half in ours. The joint tree's run judges them.
- 2026-12-23T22:10Z Read in the fifth tree's run (51443097444, kit/joint-e1 at 0658efee2): on Linux arm64 both apps' application object has the name the app declares, and the stored trees match (114 and 312 objects).
  - What macOS gives as the application's name: "node", for both test apps, while their windows have their own names (description.window-name). Those apps are started with Node and have no application bundle; that this is where the name comes from is my reading, not something the check shows.
- 2026-12-23T22:10Z checked: What macOS gives as the application's name is read and written down
- 2026-12-23T22:44Z done

## Result

On main in 3bc3dea71: every app of ours has its own name for assistive programs on Linux; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

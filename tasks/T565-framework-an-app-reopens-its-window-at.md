---
id: T565
title: Framework: an app reopens its window at the size it kept
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-22
updated: 2026-12-23T20:41Z
---

## Goal

An app has no way today to open its window at a size it kept: every window opens at the size its package file names (T561). The rule for our apps is that working state, window sizes included, comes back from the database when the app is opened again (D501).

What is asked: a window's size is something an app can read when it changes and give when the window opens, so that it can keep it in its database and restore it. Where the window goes on the screen is not the app's to say on our desktop; whether the compositor puts a reopened window back where it was is its own question, named here and not answered.

## Done when

- [x] An app can read its window's size as it changes, and open its window at a size it gives; the size from the package file is the first size only
- [x] The same call works for a kept app's reopened window
- [x] kit/docs/app-structure.md says how an app keeps and restores the size, with the template doing it; changes.md has the entry
- [x] Whether the compositor restores a reopened window's place is put as a question, with what other systems do

## Log

- 2026-12-23T08:04Z From T668's design: the app is told of a window's size only when the person set it, by dragging an edge.
  - A window's first size, and a size the framework cut to the screen, are not reported. So a window nobody resized takes its size from its document again.
- 2026-12-23T17:18Z assigned: t674-canvas-zoom
- 2026-12-23T17:26Z started
- 2026-12-23T17:30Z The renderer patch and the app side are written, on kit/t565-kept-size (ba8b4a87e); nothing has run yet.
  - The patch is one read-only value, whether the person is resizing the window: kit/patches/rune/proposed/window-being-resized.patch, on f809ec8b.
  - In the framework: <Window initialSize> gives the size kept, onResizeEnd tells it once, as the person lets go of the edge. The template keeps it in its database.
  - kit does not build at today's pin without the patch, so the branch waits for the pin after the next one. A hosted trial with the patch is started.
- 2026-12-23T17:31Z The question of a reopened window's place is with the coordinator, with what macOS, Windows, the Wayland session protocol and GNOME do.
  - Recommended: the desktop puts it back, for windows an app names by a key, as T423's work; the size stays the app's.
- 2026-12-23T17:31Z checked: Whether the compositor restores a reopened window's place is put as a question, with what other systems do
- 2026-12-23T17:31Z Item 4: the coordinator has put the question to the owner, on T423. The renderer patch goes into the pin after in-pin-e.
- 2026-12-23T17:37Z The first trial did not build: one caller of a function I changed was missed (kit/crates/backend-rune/src/lib.rs). Fixed at a237f7cf7; the renderer's crates had compiled with the patch on Linux. Second trial: gh-51396420190.
- 2026-12-23T17:53Z The second trial (gh-51396420190) built with the patch, and the person's size is told once, with nothing told of the app's own sizes. With every size told instead, the check fails throughout.
  - It found one gap: the renderer opened the next window at the dragged size though the app gave none back. Mended at 36654b264.
  - One case of the check was wrong: sway tells a window no room, so the size larger than the screen is now tried in our compositor. Third trial: gh-51399654297.
- 2026-12-23T18:06Z checked: kit/docs/app-structure.md says how an app keeps and restores the size, with the template doing it; changes.md has the entry
- 2026-12-23T18:06Z The third trial (gh-51399654297, arm64, with the patch) is read: every line passes but one, whose expected number was wrong (it left out the 28 points of our compositor's bar). The window was right, and the number is mended, not run again.
  - With the mend for the next window's size taken out, not-kept fails, as it should.
  - The branch is on main's e06b36969 now, at the head of kit/t565-kept-size. It waits for the pin with window-being-resized.patch, then for a full run with macOS.
- 2026-12-23T18:44Z On kit/d-first-frame at 797a9e7a8, two commits over kit/base-d (1e7f0da11): the held window's layout (T865) and the kept size (T565), without their patches, which are in the pin.
  - Where they meet, a loading window is laid out at the size the person left it: new case first-size.*.kept.
  - Types and the plain tests pass. A hosted trial runs (gh-51410083616).
- 2026-12-23T18:57Z Hosted trial of kit/d-first-frame at 797a9e7a8 (gh-51410083616, arm64, the pin's own build): 0 failures in kept-size, first-size, view-size, content-size, first-content, min-prop, min-size, template and the protocol tests.
  - Three breaks fail as expected:
  - the next window takes the dragged size: kept-size.not-kept;
  - a held window laid out without the kept size: first-size.told.kept and .made.kept;
  - every size told: first-size.told for a document.
  - Not run: macOS and x86_64. The head is with the coordinator for tree D.
- 2026-12-23T20:09Z On main in 8297f3d5e: an app hears its window's size when the person has let go, and opens at the size it gives. Its author reads the macOS lines and closes the task.
- 2026-12-23T20:09Z checked: An app can read its window's size as it changes, and open its window at a size it gives; the size from the package file is the first size only
- 2026-12-23T20:09Z checked: The same call works for a kept app's reopened window
- 2026-12-23T20:09Z On main in tree D (8297f3d5e). Read in its run (51420238207): kept-size, 10 checks on Linux arm64, 0 failures.
  - On macOS the check ended on an import it did not need, mended by the coordinator; then 7 of 7 (51424027439). x86_64 still to read.
- 2026-12-23T20:40Z The x86_64 half of tree D's run (51420238207): kept-size has 9 of its 10 checks passing and no failure; the tenth, kept-size.screen, is UNJUDGED there, for want of a compositor on that runner. arm64 judged it: 10 of 10.
- 2026-12-23T20:41Z done

## Result

An app opens its window again at the size the person left it, on main in tree D (8297f3d5e): 10 of 10 checks on Linux arm64, 9 and one not judged on x86_64, 7 of 7 on macOS. Reopening inside the same running app is judged on Linux only. Files keeps each window's size with it (T1015, in the next tree).

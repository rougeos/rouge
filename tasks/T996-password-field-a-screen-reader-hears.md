---
id: T996
title: Password field: a screen reader hears that a character was typed
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

A person who uses a screen reader hears nothing while they type a password: neither that a key was taken, nor how many characters the field holds. The lock screen's field is the first one they meet.

The letters themselves are never told to a reader, and that stays so. What is missing is one dot for each letter, as other systems tell it.

Read in the code on 2026-12-23 (T984), not yet tried: on Linux the renderer can tell a dot a letter, but it is never given the field's text. macOS has not been looked at.

## Done when

- [x] On Linux, a reader is told one dot for each character of a password field, and each change of their number, on the lock screen too
- [x] A check reads the whole accessibility tree and its events while a password is typed, and finds no letter of it
- [x] macOS is looked at, and does the same or has its own task

## Log

- 2026-12-23T19:32Z started
- 2026-12-23T19:33Z Whether other systems tell the number of characters, read in public sources before anything is built: yes, one mask character for each character typed, and never the letters.
  - GTK: an entry with hidden text once gave a reader an empty string; that was reported as a fault and changed to give the masked text (bugzilla.gnome.org 681591, fixed).
  - Safari on macOS: the value of a password field is its mask characters, and a maintainer refused an empty string in its place, asking for a mask as long as the input (bugs.webkit.org 248717).
  - Chromium: "if the user types hunter2 we expose *******" on the systems other than macOS (codereview.chromium.org 2934993002).
  - The German federal accessibility handbook asks for it: the value is not told while it is masked, and a string of black dots, as long as the input, is told in its place (its requirement 615).
  - Not found in Apple's or Microsoft's own documentation: only that a field says it is protected.
  - What it gives away is the length, which the dots on the screen show already.
- 2026-12-23T19:38Z How it is done: a patch proposed for the renderer (`kit/patches/rune/proposed/password-dots.patch`, on ebdc7cf0) and the checks, on `kit/t996-password-dots` at b9b9a23c6, which stands on T984 and T981; the first build and run are going (gh-51420948963, Linux arm64).
  - The renderer gave its accessibility side no text at all for a password field. It now gives one dot for each character, where the dots are drawn, with the caret among them.
  - The dots are made from the number of characters alone. The field's text is never handed on, so a letter cannot reach the tree; this is one small file to read (`a11y/text/secure.rs`).
  - The same code serves macOS, so the field's value there should be the dots too: `description.password` asks for it on both systems. Not seen yet.
  - Checks: `description.password-typed` types five letters and takes one away with real keys, and wants five dots come and one gone and no letter in any signal; `lock-told` does the same on the lock screen, and reads the whole tree.
- 2026-12-23T19:51Z Checked on Linux arm64 at b9b9a23c6, in a build with the patch and T981's (gh-51420948963): every line passes.
  - `description`, three rounds: the field's content is read as eight dots for eight letters. Five letters typed with real keys are five signals of one dot each, and one taken away is one dot gone. Before the patch the content was nothing and there was no signal (gh-51418457713).
  - `lock-told`, once: seven letters on the lock screen are seven dots come, seven dots read and the caret after the seventh.
  - No letter is in any signal or in the whole tree, on either screen.
  - `assistive` (the two stored trees, unchanged, three rounds), the rest of `lock-screen` (39) and `prototypes` (288) pass.
  - Not seen: macOS, x86_64. Not checked: a password field that shows its letters. The patch tells dots there too, but no control of ours can show them yet, so no check reaches it.
  - Ready for a joint tree with the next renderer pin: the own diff is dccc22e51..b9b9a23c6, one commit. Its checks fail without the patch, so it lands with the pin that has it.
  - The last item stays open until a macOS run has read the field.
- 2026-12-23T19:51Z checked: On Linux, a reader is told one dot for each character of a password field, and each change of their number, on the lock screen too
- 2026-12-23T19:51Z checked: A check reads the whole accessibility tree and its events while a password is typed, and finds no letter of it
- 2026-12-23T20:10Z On the main of tree D (8297f3d5e), after T984 and T981: `kit/t996-on-d` at dcd3b4fa9, this task's own change the same as before. A hosted job runs the checks again there, with the parts for several surfaces too (gh-51427374754).
- 2026-12-23T20:30Z On the new main with all three together (kit/t996-on-d, dcd3b4fa9, both renderer patches; hosted run gh-51427374754, arm64): description twice, assistive twice (stored trees 114 and 312 match), lock-screen (39 and the 2 about the dots), prototypes (288), shell, shell-inspect and several-surfaces pass; no FAIL.
  - Not judged there for want of our compositor: overlay-surfaces and several-surfaces' half in ours. The joint tree's run judges them.
- 2026-12-23T22:10Z Read in the fifth tree's run (51443097444, kit/joint-e1 at 0658efee2):
  - Linux arm64: description.password, description.password-typed and the lock screen's two lines pass, with the patch in the renderer's pin.
  - macOS, looked at: the field reads as eight dots for eight letters, with no letter anywhere.
  - Not looked at on macOS: what a reader is told while a password is typed. That check runs on Linux only. So the last item stays open until the coordinator says whether it is a task of its own.
- 2026-12-23T22:27Z macOS, heard with VoiceOver on the test VM, in a build whose renderer pin has the dots (680fcd534). Three letters typed with real keys, one taken away.
  - No letter is said. In a plain field of ours, the control, each letter is.
  - Another process reads one dot for each character: 1, 2, 3, then 2. In a build from before the patch it reads no value at all.
  - VoiceOver's caption shows nothing new for a character, in our field and in the Mac's own password field alike. Whether it makes a sound is not in a caption, so not known.
  - One difference: the Mac's own password field gives another process an empty text, not dots, so ours tells the length there and the Mac's does not.
  - The number of letters that VoiceOver says in the test app is that app's own readout, silenced for this.
- 2026-12-23T22:27Z checked: macOS is looked at, and does the same or has its own task
- 2026-12-23T22:27Z On the one difference: I propose to keep the dots on macOS too, for the coordinator to decide.
  - Safari does the same there: a password field's value is its mask characters, and a maintainer refused an empty text in their place (source above). The Mac's own field gives an empty text.
  - What it costs: another process that may read the screen learns the length, which the window already shows as dots.
- 2026-12-23T22:29Z Decided by the coordinator (2026-12-23T22:29Z): the dots stay on macOS, so the length is told there too. Whoever may read the screen sees them in the window anyway, and Safari does the same.
- 2026-12-23T22:44Z done

## Result

On main in 3bc3dea71: a screen reader hears that a character was typed, one dot each and never a letter, on Linux and on macOS; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).

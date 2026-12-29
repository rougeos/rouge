---
id: T2486
title: Focus: a field in the place of the focused one gets no focus when a second change follows at once
status: done
owner: t741-commands
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

A field with `autoFocus` that takes the place of the focused control gets the focus (T1629). It does not when the program changes something else right after, before the surface has drawn.

A surface can take several changes at once. What was removed is known for the last of them alone, so the focus still seems to be on something.

Found with the list of shortcuts (T741): the launcher's key turns the list into the launcher, and what is typed then goes nowhere. No surface on main makes two such changes today.

## Done when

- [x] The case is a check that fails today: on a shell surface, a field takes the place of the focused one, and a second change follows at once
- [x] The new field has the focus and the next key reaches it, with one change or several
- [x] Windows and shell surfaces both, and a focus that is on something else stays where it is

## Log

- 2026-12-28T22:08Z started
- 2026-12-28T22:08Z The check is on kit/t741-focus-later as a commit of its own (9732cbe5e5: a second window under both compositors, a shell surface under sway), its run on the unrepaired code is gh-52395814244. The repair is the commit after it: what each change removed is kept until the window or the surface takes it
- 2026-12-28T22:20Z Seen red before the repair (gh-52395814244: a shell surface, with 'focused' empty and nothing typed), green after it twice, and two faults put in are caught (gh-52395870588: 26 lines, on a surface and on a second window)
  - All tests of the framework's core and of the backend pass (gh-52395904156). The window's case is made exact in 4f6669fec3 and runs on both processors
  - Clippy finds nothing here, and one line of another branch in kit/joint-67, told to the coordinator
- 2026-12-28T22:38Z Handed in for the 67th: kit/t741-focus-later 4f6669fec3. Its part passes whole (26 lines) and four faults put in are caught (gh-52397798053)
- 2026-12-28T22:38Z checked: The case is a check that fails today: on a shell surface, a field takes the place of the focused one, and a second change follows at once
- 2026-12-28T22:38Z checked: The new field has the focus and the next key reaches it, with one change or several
- 2026-12-28T22:38Z checked: Windows and shell surfaces both, and a focus that is on something else stays where it is
- 2026-12-28T22:39Z Read by the coordinator and on the tree of the 67th build (4f6669fec3).
- 2026-12-28T22:43Z The same on x86_64: the part whole, and the four faults caught (gh-52397821562). Joined on kit/joint-67
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-28T23:34Z In the 67th's framework run one line of the popovers was red once on arm64: a popover with a field was drawn 24 ms after the press, 5 ms without one (os.surface.field.open-soon; 9 and 4 on main). Being measured, the 66th and the 67th in turns on one machine, whether that is this change, the renderer, the compositor or the machine.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). A field that takes the place of the focused one has the focus, also when more changes follow at once.

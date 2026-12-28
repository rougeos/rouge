---
id: T1724
title: Motion: Reduce Motion fades a movement, as the page says, and an app can tell that it is on
status: in-progress
owner: t1724-reduce-motion
area: kit
created: 2026-12-26
updated: 2026-12-27T22:02Z
blocked: Item 2 on macOS: a person has to switch Reduce Motion in System Settings while an app runs. A hosted Mac cannot, and nobody changes a setting on the owner's Mac. Everything else is on main.
---

## Goal

With Reduce Motion on, something that slides into place appears at once. The page on motion (kit/docs/motion.md, the row "Move") says that it fades.

Found in two design rounds on 2026-12-26: the back swipe (T973), whose button goes at once instead of fading, and the menu bar over full screen apps (T1639).

An app cannot help itself: nothing tells it that the setting is on.

It is to be seen first whether the page or the program is wrong: a fade in place is what other pieces of the desktop do.

## Done when

- [x] What a movement does with Reduce Motion is decided and is the same on the page and in the program
- [ ] An app can ask whether Reduce Motion is on, and is told when it changes, on Linux and on macOS
- [x] A check with the setting on, seen red without the change

## Log

- 2026-12-27T14:59Z The smallest example, found while the menu bar over full screen apps was tried (T1639):
  - A bar that is out of sight above the window and comes down: `absolute inset-x-0 h-7 motion-move`, at `-top-7` or `top-0` by a state. With Reduce Motion the drawn record shows it at its new place in one frame, fully opaque: no fade.
  - The cause was read in the renderer: a position counts as movement and is made instant, and nothing adds a fade.
- 2026-12-27T15:32Z assigned: t1724-reduce-motion
- 2026-12-27T15:32Z started
- 2026-12-27T15:34Z Plan sent to kit-coordinator: no renderer patch; Move elements whose own place changes fade in at the new place (core + backend); hook useIsMotionReduced in @rouge-kit/react. Waiting for the answer.
- 2026-12-27T15:35Z Coordinator agreed the plan. motion-move uses: one in product code (the prototype desktop's end edge), changes a margin, stays at once; nothing in the product starts to fade.
- 2026-12-27T15:39Z Written: travel flag on motion-move/-out (both resolvers), Plan::travels, backend-rune motion_reduced.rs (fade at new place, landing as the setting comes on), event motionreduced and useIsMotionReduced. TS style tests 31 pass. Rust not yet built.
- 2026-12-27T15:42Z Committed 52f2934608 and pushed. Hosted job gh-52131946575 running: build with test-hooks, interface lists, core and style tests, npm test, behaviour part motion-reduced, conformance motion and enter-delay.
- 2026-12-27T16:16Z First clean run of motion-reduced: all but the two fade checks pass; a single change stayed unseen, as a view's wake for a time already come brings no frame. Now an update of the state lets it in. Running clean then seven faults.
- 2026-12-27T16:34Z Cause of the element left unseen: the built subtree was kept from before (memo), fixed at c4a836ab0. Clean run, faults and regressions running: gh-52138371854, gh-52138394975.
- 2026-12-27T17:16Z Verified on cda951db1: clean motion-reduced 13/13 and the regression run green (gh-52141955386); fade-again caught by the strengthened every-frame check (gh-52141941487), the other 7 faults on c4a836ab0 (gh-52138371854). In the forty-third tree; macOS not checked.
- 2026-12-27T17:16Z checked: What a movement does with Reduce Motion is decided and is the same on the page and in the program
- 2026-12-27T17:16Z checked: A check with the setting on, seen red without the change
- 2026-12-27T18:03Z Taken out of the forty-third. The joint run 52143646931 is red in two behavior parts because of it, on both processor types.
  - The prototypes' check reads the class `motion-move` with a pattern that does not know its new word (one optional group).
  - The first flick after the setting is switched on goes 15% too far (part `flick`). The cause is being traced; then it lands with the forty-fourth.
- 2026-12-27T18:03Z Out of the forty-third: red in flick (reduced-motion, first stroke) and in prototypes' behaviour (its pattern of --ui-spring). Pattern and the clippy clones repaired on the branch; tracing flick in gh-52149409307.
- 2026-12-27T19:17Z No landing as Reduce Motion comes on (coordinator's choice). arm64 clean: 1246 lines PASS, 0 FAIL (joint tree without the piece: 1233), unit, core, clippy, npm green (52152712540); all 8 faults caught (52152758462); x86_64 behaviour 1246 PASS, 0 FAIL (52152730941, job cut at 45 min during npm). Rerunning x86_64 npm (52158509265) and the macOS proof (52158493046).
- 2026-12-27T19:31Z Ready for the forty-fourth at f1116cb95. x86_64 npm green (52158509265: 2659 pass, 0 fail). macOS (52158493046): the hook says full at start and follows the test override both ways; a write of the system setting to on was told to the running app, the write back to off was not (a new process read off): a defaults write is not the Settings switch, so the real switch is not proven on macOS.
- 2026-12-27T19:37Z macOS, read in gh-52160669114 (no build of ours): the hosted Mac has Reduce Motion ON before anything is written (a new process reads true; stored 1).
  - So the app was right to start as told reduced (gh-52159586793): that corrects my earlier note that the reason was unknown. mac.sh's first line was wrong to expect full; the run that passed it (gh-52158493046) read the label before the first view had told the app.
  - AppKit's own program does not hear a written default: it read true for 40 s and got no notification, while new processes read each write. So no line about our app can be drawn from a write, and the write to on in gh-52158493046 did not reach the app either.
  - Item 2 on macOS: the setting on is read at start, and the hook follows the test override both ways; being told of a change of the real setting while running is not checked.
- 2026-12-27T20:22Z On main with 263f8fea7. The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600.
  - Open, item 2: on macOS an app reads the setting as it starts; that it hears a change of the real setting while it runs is not shown yet. A hosted Mac cannot show it.
- 2026-12-27T22:02Z Nothing left for me to do: the piece is in the coordinator's forty-fourth tree (f1116cb95, accepted); waiting on its whole run and the landing.
- 2026-12-27T22:02Z blocked: Item 2 on macOS: a person has to switch Reduce Motion in System Settings while an app runs. A hosted Mac cannot, and nobody changes a setting on the owner's Mac. Everything else is on main.

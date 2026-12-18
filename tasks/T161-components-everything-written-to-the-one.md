---
id: T161
title: Components: everything written to the one structure, styled through Tiwi (D94)
status: in-progress
owner: component structure agent
area: kit
created: 2026-12-18
updated: 2026-12-18T10:03Z
---

## Goal

The owner, 2026-12-18, on reading the code examples: "Neither of the code examples use Tiwi. Have we not been using Tiwi at all? It was part of the design to have tiwi in both TSX in rust. Look at [the reference app] and [its working rules] to understand how I like to structure components, and update all of our components to match if needed." Decided as D94; the rules are kit/docs/component-style.md. Every component file under kit/ (the library, the apps, the prototypes, the canvas) is converted to them, in stages that change no picture and no behaviour, landed between other work, and a check keeps new code to them.

## Done when

- [ ] An audit: every component file against every rule, as a table of counts, and a plan in small stages ordered so that files other branches have in flight come last
- [ ] A check in the unit job fails on a file that breaks a rule a machine can judge (the three sections in order, class strings in JSX, bare-adjective booleans in a props interface, spread props, static-property parts, more than one exported component in a file), with a list of files not converted yet that only shrinks
- [ ] The component library converted: every file to the structure, booleans as predicates, one component a file named after it, Row and Column without gap and align props; every caller updated in the same stage
- [ ] The apps, the prototypes and the canvas's own code converted; the list of files not converted yet is empty and the section 'Not converted yet' is removed from the rules
- [ ] Each stage proven: the pictures of every entry identical before and after, the behaviour checks unchanged and passing; each workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:57Z started
- 2026-12-18T07:05Z Stage 0: audit of 121 .tsx files with an oxc-parser analyzer (packages/components/test/component-structure.mjs); 3 pass, 2 out of scope (Tiwi's own tests), 116 listed. Record and plan in kit/docs/records/component-structure-audit.md. Stage 1: the check (component-structure.test.mjs) passes locally in a build machine with the components' npm test (30 pass); pushed as kit/t161-1.
- 2026-12-18T07:06Z Stage 1 per the coordinator's answers: style-conformance fixture and conformance apps out of scope (list now 114); a listed path that no longer exists fails with 'moved or removed: update or drop this line'; isInitiallyChecked recorded as the owner's point. Pushed again to kit/t161-1. Remote build machine unreachable today (coordinator): picture comparisons will run in the local build machine through the lock.
- 2026-12-18T07:30Z Stage 1 run 50245333682 on 7db1a19a: every arm64 job and macOS passed (unit included); x86_64 conformance was still running. Ready to land.
- 2026-12-18T07:32Z Stage 1 landed on main as 8b9ebfc7 (signed) on run 50245333682 (arm64 and macOS green, read by the coordinator). The check run on main after the Messages landing: 4 of 4 pass.
- 2026-12-18T07:39Z Stage 2 (kit/t161-2): toggles.tsx split into switch.tsx (git mv), checkbox.tsx, radioGroup.tsx, segmentedControl.tsx and useControlled.ts; each control names its own props (isChecked, isInitiallyChecked, isMixed, isDisabled, hasEqualSegments; options' isDisabled and isIconOnly) and maps them to pressable(); Button.tsx untouched. Template classes identical to before, token for token (script comparison, 17 elements). tsc clean, components unit tests 30/30. Remote build machine unreachable (coordinator): native module built in the local build machine through the lock; pictures of every entry before and after now rendering there.
- 2026-12-18T07:57Z Stage 2 verified in the local build machine (remote unreachable): pictures of every entry (packages/components, apps/prototypes, apps/tasks, apps/canvas/examples, apps/canvas/entries; scale 1 and 2, light and dark) on main and on the stage: 624 each, 618 byte-identical. The 6 others: the code example page that shows examples/tsx/toggles.tsx's source (the prop rename in the shown text; the live part identical), and design-motion loops, which also differs between two renders of main alone. Behaviour parts main, switch, prototypes, settled, prototypes-settled passed (324 PASS), tasks passed (92 PASS). tsc clean; components unit 30/30. Pushed kit/t161-2 rebased on main (b14f2b6f's workflow included).
- 2026-12-18T08:15Z Stage 2 run 50252412929 on 5d80355f: passed (arm64: build, unit-pictures, conformance, both behaviour shards). Ready to land.
- 2026-12-18T08:43Z Stage 2 merged with main (c8580417: T162, T146, T166, T169, T164, T157): new callers renamed (examples notifications.tsx and settingRow.tsx, windows.canvas.tsx, toolbarSubtitleSizes.canvas.tsx import); style-rules conflict resolved keeping T164's new rule and one ring-matching implementation (main's, which reads across lines). tsc clean; components unit 31/31; examples test 8/8. Pictures, main against the stage, every entry, scale 1 and 2, light and dark: 640 each, 634 identical; the 6 others are the switch-and-checkbox example page (renamed prop in the shown source) and design-motion loops (differs between renders of main alone). The 'Play sounds' label is still missing on main after T162: the labelled switch's label is truncate plus flex-1 (basis 0, min width 0) in a row sized to its content, so it gets no width. Pushed.
- 2026-12-18T09:00Z Stage 2 merged run 50259423843 on 25a58c9f: passed on arm64. Ready to land.
- 2026-12-18T09:01Z Stage 2 (the toggles as four files, props as predicates) landed on main as 5714a9cd (signed) on run 50259423843, read by the coordinator (every arm64 job green; 7 jobs). TSX only: the owner's canvas reloaded it, healthy, 160 entries; the structure test passes on main (4 of 4). Found by the agent, not fixed: a Switch with a visible label in a row sized to its content shows no label (the label is truncate plus flex-1, so it has no width to start from); it shows on the code example page 'Switch and checkbox' as a missing 'Play sounds'. To fix in stage 3's branch as its own commit.
- 2026-12-18T09:01Z Stage 2 landed (5714a9cd). Scratch copy in the build machine deleted (2.3 GB). Stage 3 (fields) started on kit/t161-3 from main e31546ee.
- 2026-12-18T09:24Z Stage 3: Switch label fix. A first try (label truncate alone, row justify-between) showed the label in content-sized rows but changed the settings list at scale 1 (truncate clips to the text's box and cut the last ink column of one glyph). Now the label is min-w-0 text-ellipsis (ellipsis without clip): settings list identical, 'Play sounds' shown, long labels still end in an ellipsis in a narrow row (checked with a scratch entry). Full pictures and behaviour running on the local build machine (remote unreachable).
- 2026-12-18T09:44Z Stage 3 pushed: kit/t161-3 at daf1a411 (fields.tsx split into textInput.tsx and textArea.tsx with predicate props; Switch label fix as its own commit f21a9964, label min-w-0 text-ellipsis, row justify-between). Local build machine (remote unreachable): pictures 640/640, 635 identical; differs only code-examples--switch-and-checkbox (Play sounds now shown, scale 1 and 2) and design-motion--loops (not deterministic). New check switch.label-shown-in-content-sized-row fails on main (44 px), passes on the branch (118 px). tsc clean, components unit 31/31, behaviour main,switch,prototypes pass. Run 50268956335.
- 2026-12-18T10:02Z Stage 3: run 50268956335 on kit/t161-3 (daf1a411) passed, arm64, all 7 jobs. Ready for the coordinator to land.
- 2026-12-18T10:03Z Stage 3 landed on main as da9cfbef (run 50268956335 read: 7 arm64 jobs green; merged cleanly onto main after the cleanup, the corner fix, the icons and the Files toolbar; no text field on the merged tree uses an old prop name; structure test 4 of 4). The labelled switch bug is fixed with it.
- 2026-12-18T10:03Z Stage 4 (Slider, Icon, Shortcut) started on kit/t161-4 from origin/main da9cfbef.

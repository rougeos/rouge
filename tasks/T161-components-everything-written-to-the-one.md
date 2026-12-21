---
id: T161
title: Components: everything written to the one structure, styled through Tiwi (D94)
status: done
owner: guidelines agent
area: kit
created: 2026-12-18
updated: 2026-12-21T05:45Z
---

## Goal

The owner, 2026-12-18, on reading the code examples: "Neither of the code examples use Tiwi. Have we not been using Tiwi at all? It was part of the design to have tiwi in both TSX in rust.

Look at [the reference app] and [its working rules] to understand how I like to structure components, and update all of our components to match if needed."

Decided as D94; the rules are kit/docs/component-style.md.

Every component file under kit/ (the library, the apps, the prototypes, the canvas) is converted to them, in stages that change no picture and no behaviour, landed between other work, and a check keeps new code to them.

## Choice

Point (1), the names for uncontrolled props, and point (3), the code view's exception: both settled as you answered.
Here are the actual examples you asked for on point (2), the two spreads that remain.

Spread A: a menu's trigger, which APP code writes. Today:
<Menu label="Edit" entries={EDIT} onAction={setChosen}
trigger={(props) => <Button {...props}>Edit</Button>} />
The menu hands the app a bag of props (the handler that opens it, whether it is open, the popup kind, a test id) and the app must spread the bag onto its button.
Forget the spread and the menu never opens.

Proposed, with a useMenuTrigger() hook that our Button and IconButton read by themselves:
<Menu label="Edit" entries={EDIT} onAction={setChosen}
trigger={<Button>Edit</Button>} />
The app writes an ordinary button. An app that makes its own kind of trigger calls the hook and passes each prop by name:
const trigger = useMenuTrigger();
return <Chip isOpen={trigger.isOpen} onPress={trigger.onPress}>Filters</Chip>;

Spread B: inside the LIBRARY only, never in app code.
Every pressable control (button, icon button, checkbox, joined member) builds its accessibility and press props with one helper and spreads the result onto its own element. In button.tsx today:
const host = pressable(press, forced);
return (
<ButtonFrame $variant={variant} style={controlStyle(m)} {...host}>
The helper returns about ten props (role, name, pressed, disabled, open, the press handlers, focus).
Without the spread, each of the four controls would list those ten by hand, and a new one added to the helper would have to be added in four places.

My recommendation: change A (app code then spreads nothing), keep B as the one exception, inside the library only.

1. Change A to the hook, keep B inside the library (recommended)
2. Change A to the hook, and remove B too: each control lists the props by name
3. Leave both as they are
4. Something else (I'll write it)

Lean: 1

## Answer

- 2026-12-21T04:33Z option 4: Something else (I'll write it); Could we build a standard "pressable context" that menus use (but that could be used for other things) and we replace pressable with a usePressable. This way we only keep the B spread, and all the core components by default support a parent wanting to inject things.

## Done when

- [x] An audit: every component file against every rule, as a table of counts, and a plan in small stages ordered so that files other branches have in flight come last
- [x] A check in the unit job fails on a file that breaks a rule a machine can judge (the three sections in order, class strings in JSX, bare-adjective booleans in a props interface, spread props, static-property parts, more than one exported component in a file),
  - with a list of files not converted yet that only shrinks
- [x] The component library converted: every file to the structure, booleans as predicates, one component a file named after it, Row and Column without gap and align props;
  - every caller updated in the same stage
- [x] The apps, the prototypes and the canvas's own code converted; the list of files not converted yet is empty and the section 'Not converted yet' is removed from the rules
- [x] Each stage proven: the pictures of every entry identical before and after, the behaviour checks unchanged and passing; each workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:57Z started
- 2026-12-18T07:05Z Stage 0: audit of 121 .tsx files with an oxc-parser analyzer (packages/components/test/component-structure.mjs); 3 pass, 2 out of scope (Tiwi's own tests), 116 listed.
  - Record and plan in kit/docs/records/component-structure-audit.md.
  - Stage 1: the check (component-structure.test.mjs) passes locally in a build machine with the components' npm test (30 pass); pushed as kit/t161-1.
- 2026-12-18T07:06Z Stage 1 per the coordinator's answers: style-conformance fixture and conformance apps out of scope (list now 114);
  - a listed path that no longer exists fails with 'moved or removed: update or drop this line'; isInitiallyChecked recorded as the owner's point.
  - Pushed again to kit/t161-1. Remote build machine unreachable today (coordinator): picture comparisons will run in the local build machine through the lock.
- 2026-12-18T07:30Z Stage 1 run 50245333682 on 7db1a19a: every arm64 job and macOS passed (unit included); x86_64 conformance was still running. Ready to land.
- 2026-12-18T07:32Z Stage 1 landed on main as 8b9ebfc7 (signed) on run 50245333682 (arm64 and macOS green, read by the coordinator). The check run on main after the Messages landing: 4 of 4 pass.
- 2026-12-18T07:39Z Stage 2 (kit/t161-2): toggles.tsx split into switch.tsx (git mv), checkbox.tsx, radioGroup.tsx, segmentedControl.tsx and useControlled.ts;
  - each control names its own props (isChecked, isInitiallyChecked, isMixed, isDisabled, hasEqualSegments; options' isDisabled and isIconOnly) and maps them to pressable(); Button.tsx untouched.
  - Template classes identical to before, token for token (script comparison, 17 elements). tsc clean, components unit tests 30/30.
  - Remote build machine unreachable (coordinator): native module built in the local build machine through the lock; pictures of every entry before and after now rendering there.
- 2026-12-18T07:57Z Stage 2 verified in the local build machine (remote unreachable): pictures of every entry (packages/components, apps/prototypes, apps/tasks, apps/canvas/examples, apps/canvas/entries; scale 1 and 2, light and dark) on main and on the stage: 624 each, 618 byte-identical.
  - The 6 others: the code example page that shows examples/tsx/toggles.tsx's source (the prop rename in the shown text; the live part identical), and design-motion loops, which also differs between two renders of main alone.
  - Behaviour parts main, switch, prototypes, settled, prototypes-settled passed (324 PASS), tasks passed (92 PASS). tsc clean; components unit 30/30.
  - Pushed kit/t161-2 rebased on main (b14f2b6f's workflow included).
- 2026-12-18T08:15Z Stage 2 run 50252412929 on 5d80355f: passed (arm64: build, unit-pictures, conformance, both behaviour shards). Ready to land.
- 2026-12-18T08:43Z Stage 2 merged with main (c8580417: T162, T146, T166, T169, T164, T157): new callers renamed (examples notifications.tsx and settingRow.tsx, windows.canvas.tsx, toolbarSubtitleSizes.canvas.tsx import);
  - style-rules conflict resolved keeping T164's new rule and one ring-matching implementation (main's, which reads across lines). tsc clean; components unit 31/31;
  - examples test 8/8. Pictures, main against the stage, every entry, scale 1 and 2, light and dark: 640 each, 634 identical;
  - the 6 others are the switch-and-checkbox example page (renamed prop in the shown source) and design-motion loops (differs between renders of main alone).
  - The 'Play sounds' label is still missing on main after T162: the labelled switch's label is truncate plus flex-1 (basis 0, min width 0) in a row sized to its content, so it gets no width. Pushed.
- 2026-12-18T09:00Z Stage 2 merged run 50259423843 on 25a58c9f: passed on arm64. Ready to land.
- 2026-12-18T09:01Z Stage 2 (the toggles as four files, props as predicates) landed on main as 5714a9cd (signed) on run 50259423843, read by the coordinator (every arm64 job green; 7 jobs).
  - TSX only: the owner's canvas reloaded it, healthy, 160 entries; the structure test passes on main (4 of 4).
  - Found by the agent, not fixed: a Switch with a visible label in a row sized to its content shows no label (the label is truncate plus flex-1, so it has no width to start from);
  - it shows on the code example page 'Switch and checkbox' as a missing 'Play sounds'. To fix in stage 3's branch as its own commit.
- 2026-12-18T09:01Z Stage 2 landed (5714a9cd). Scratch copy in the build machine deleted (2.3 GB). Stage 3 (fields) started on kit/t161-3 from main e31546ee.
- 2026-12-18T09:24Z Stage 3: Switch label fix.
  - A first try (label truncate alone, row justify-between) showed the label in content-sized rows but changed the settings list at scale 1 (truncate clips to the text's box and cut the last ink column of one glyph).
  - Now the label is min-w-0 text-ellipsis (ellipsis without clip): settings list identical, 'Play sounds' shown, long labels still end in an ellipsis in a narrow row (checked with a scratch entry).
  - Full pictures and behaviour running on the local build machine (remote unreachable).
- 2026-12-18T09:44Z Stage 3 pushed: kit/t161-3 at daf1a411 (fields.tsx split into textInput.tsx and textArea.tsx with predicate props; Switch label fix as its own commit f21a9964, label min-w-0 text-ellipsis, row justify-between).
  - Local build machine (remote unreachable): pictures 640/640, 635 identical;
  - differs only code-examples--switch-and-checkbox (Play sounds now shown, scale 1 and 2) and design-motion--loops (not deterministic).
  - New check switch.label-shown-in-content-sized-row fails on main (44 px), passes on the branch (118 px). tsc clean, components unit 31/31, behaviour main,switch,prototypes pass. Run 50268956335.
- 2026-12-18T10:02Z Stage 3: run 50268956335 on kit/t161-3 (daf1a411) passed, arm64, all 7 jobs. Ready for the coordinator to land.
- 2026-12-18T10:03Z Stage 3 landed on main as da9cfbef (run 50268956335 read: 7 arm64 jobs green; merged cleanly onto main after the cleanup, the corner fix, the icons and the Files toolbar; no text field on the merged tree uses an old prop name; structure test 4 of 4).
  - The labelled switch bug is fixed with it.
- 2026-12-18T10:03Z Stage 4 (Slider, Icon, Shortcut) started on kit/t161-4 from origin/main da9cfbef.
- 2026-12-18T10:06Z Stage 4: remote build machine still unreachable ('the machine cannot be reached' from kit/tests/tools/remote status); checks run on the local build machine through the lock.
  - Converted slider.tsx, icon.tsx, shortcut.tsx (renamed from Slider/Icon/Shortcut.tsx). Renamed props: Slider ticksOnly->shouldSnapToTicks, disabled->isDisabled, follow->shouldFollowPointer;
  - Icon filled->isFilled. formatShortcut, shortcutKeys, currentPlatform are exported from shortcut-notation.ts directly.
  - Shortcut keeps plain tiwi.view arranging elements (Row gains min-w-0 and changes in stage 5).
- 2026-12-18T10:29Z Stage 4 pushed: kit/t161-4 at bfc01cf5 (bf686d01 plus a merge of origin/main). Local build machine: pictures 632/632, 626 identical;
  - the differences are the icon example's code text (filled -> isFilled) and two motion entries (loops, popup in and out) that also differ between two renders of main.
  - Trees 316, the same 5 differ. tsc clean, components unit 31/31 (structure check now allows a component's own className forwarded whole), canvas examples 8/8, behaviour main and desktop pass;
  - switch part passes on main and on the branch (a first run under load failed three timing checks). Run 50276349806.
- 2026-12-18T10:46Z Stage 4: run 50276349806 on kit/t161-4 (bfc01cf5) passed, arm64, all 7 jobs. Ready for the coordinator to land. Next: stage 5 (layout) once this lands.
- 2026-12-18T10:47Z Stage 4 landed on main as 7287593d (run 50276349806 read: arm64 green; main had four landings since, so the coordinator type-checked the merged tree and ran the structure test: clean, 4 of 4; no import by the old file names, no old prop name left).
  - Stage 5 (Row and Column) is next, from main as it is now.
- 2026-12-18T11:27Z Stage 5 (layout) started on kit/t161-5 from origin/main.
- 2026-12-18T11:31Z Stage 5: layout.tsx split into row.tsx, column.tsx, text.tsx; Row and Column are flex, a direction and min-w-0.
  - In files not converted yet (the canvas entries, stage 14) each <Row > became the same classes on the element (className, with items-center written out where Row's default was relied on), a one-line edit per site so that T145's moves merge;
  - their named components come with stage 14. tiwi(Row) declarations without an alignment gained items-center (focusring Cases, folderAndShareIcons Buttons, buttonsOnMaterial Scenes, opacityControls Header, Line, Legend).
  - The examples' generator reads row.tsx and column.tsx; the Rust stand-in Row and Column of the Styling example lose their variants; the generated halves are rewritten.
  - Table.tsx, Table.canvas.tsx, Files.tsx, Sidebar.tsx, List.tsx, Window.tsx are not touched; Window.canvas.tsx only its import.
- 2026-12-18T11:41Z Stage 4 is proven on main's run 50282002598.
- 2026-12-18T11:41Z Stage 5 pushed: kit/t161-5 at 21322f74 (11825f2a plus a merge of origin/main).
  - Local build machine: pictures 632/632, 623 identical; differs only in code shown as text (Styling example's Rust stand-in, the code view entry's own source) and loops.
  - Trees with generated ids set aside: the same but those and the overview's note. tsc clean, components unit 31/31, canvas examples 8/8, behaviour main, desktop, prototypes pass, style conformance classes 700/700 and components 67 cases equal.
  - Run 50287854322.
- 2026-12-18T11:58Z Stage 5: run 50287854322 on kit/t161-5 (21322f74) passed, arm64 and the macOS compile (added because a Rust example changed), 8 jobs. Ready for the coordinator to land.
  - Next: stage 6 (Table and List) after T191 lands.
- 2026-12-18T12:00Z Stage 5 landed on main as d5215d71 (run 50287854322 read: arm64 and the macOS compile green; merged tree type-checked, structure test 4 of 4, no use of the removed props or of layout.tsx left).
- 2026-12-18T12:01Z Stage 6 (Table and List) started on kit/t161-6 from origin/main.
- 2026-12-18T12:07Z Stage 6: table.tsx and list.tsx in sections with named styles;
  - props readonly, predicates (isNumeric, isSortable, isAlternating, isFramed, shouldBounce, shouldAutoFocus, ListItem.isDisabled), undefined for sort and reveal;
  - callers changed only where TypeScript forced it. tsc clean. Native module being rebuilt (the build machine's predates T176 and T191's crate changes) before the checks.
- 2026-12-18T12:29Z Main's run 50290849290 on stage 5 (d5215d71) failed in one check only, arm64 conformance's canvas.switch: late first visits to the code examples (SmallApp 6.2 frames, worst 6.66), the fault of T190, whose fix is the next commit on main (61820d9a, run 50292653961 in progress).
  - Everything else in the run passed. Stage 5 is judged on that next run.
- 2026-12-18T12:32Z Stage 6 pushed on kit/t161-6 (1bdeff31, merged with main at 34f6f4ce).
  - Locally: tsc clean, unit 31/31, examples 8/8, behaviour main, desktop, prototypes, tables, table-columns and lists 529 pass 0 fail, conformance scroll-bar and lists 33 pass (scroll-bar.corner.table-long-list: clearance 4.5),
  - style conformance 700/700 and 67 cases, pictures 636/636 identical at scales 1 and 2. Trees differ only in the Table code example (it shows its own source) and the motion loops.
- 2026-12-18T12:45Z Stage 5 is proven on main's run 50292653961 (on 61820d9a, which holds it): all 12 jobs green.
- 2026-12-18T12:50Z Stage 6 run 50295951707 on kit/t161-6 (34f6f4ce) passed: build, unit and pictures, conformance, behaviour in both shards. Ready for the coordinator. No .rs example changed.
- 2026-12-18T12:51Z Stage 6 (Table and List) landed on main as 6817479f (run 50295951707 read: arm64 green; merged tree type-checked, structure test 4 of 4).
  - The live canvas stayed healthy through the renames; the entry Table: resizable columns rendered from main on the Mac's renderer is byte-identical to its picture from before the stage.
  - One note for a later stage: the frame's variant is $framed where the list's are $isRounded and $shouldBounce.
- 2026-12-18T12:55Z Stage 7 (Window) on kit/t161-7: Window.tsx split into windowFrame.tsx (WindowFrame), windowContent.tsx (WindowContent) and window-context.ts (contexts, hooks, TOOLBAR_INSET, barMetrics, types);
  - props isActive, shouldShowGlyphs, WindowContent isAlone.
  - Variant keys stay style words, as component-style.md says (coordinator, option A): stage 6's isRounded, shouldBounce and isOnTitle renamed rounded, bounce and onTitle;
  - the structure check now refuses a variant key that is a predicate, with a self-test. tsc clean, unit 31/31; full checks running.
- 2026-12-18T13:11Z Stage 6 is proven on main's run 50298952729 (on 6817479f): passed, both architectures and the macOS compile.
- 2026-12-18T13:36Z Stage 7 run 50303212538 on kit/t161-7 (9e093524, merged with main) passed: build, unit and pictures, conformance, both behaviour shards (the windows part included, which hit its 300 s limit once in the loaded local build machine after all its checks passed).
  - Locally: pictures 633/636 identical (the 3 others are the motion loops), trees the same but the loops, behaviour 555 pass 0 fail, conformance scroll-bar, lists and first-frame (109 entries) pass.
  - No .rs example changed. Ready for the coordinator.
- 2026-12-18T13:37Z Stage 7 (the window frame) landed on main as 30609488 (run 50303212538 read: arm64 green; merged tree type-checked, structure test 4 of 4, which now refuses a predicate as a variant's key).
  - The canvas stayed healthy; the Tasks app's window report and our renderer's snapshot of it are as before; the Files window rendered from main is byte-identical to its picture from before the stage.
- 2026-12-18T13:38Z Stage 8 (Toolbar) on kit/t161-8 from origin/main: Toolbar.tsx is toolbar.tsx in sections, with Toolbar and its parts ToolbarTitle (now with ToolbarTitleProps) and ToolbarSpace as FC consts, every look a named style.
  - No prop renames. The renderer pin moved on main, so the native module is being rebuilt before the checks. Noted, not changed: the file's header comment shows a ToolbarGroup that does not exist.
- 2026-12-18T14:19Z Stage 8 run 50310300581 on kit/t161-8 (42dcd061, merged with main) passed: build, unit and pictures, conformance, both behaviour shards. Locally: tsc clean, unit 31/31, examples 8/8;
  - pictures 645/648 identical (the 3 others the motion loops), trees the same but the loops; conformance scroll-bar, lists and first-frame (112 entries) pass;
  - behaviour prototypes, lists and fade pass, and main (135) and menus+desktop+tables (159) pass on both trees run apart.
  - Run together, main, menus, desktop and tables exceed behaviour.sh's 300 s limit for that one python process on the build machine (exit 124, nothing failed, on both trees' parts alike);
  - the workflow splits them into shards. No .rs example changed.
  - Ready for the coordinator.
- 2026-12-18T14:20Z Stage 8 (the toolbar) landed on main as 9e055d2f (run 50310300581 read: arm64 green; merged tree type-checked, structure test 4 of 4).
  - The canvas stayed healthy; the Files window rendered from main on the Mac's renderer compared with its picture from before the stage.
- 2026-12-18T14:20Z Stage 7 is proven on main's run 50306551443 (on 30609488): passed, both architectures and the macOS compile.
- 2026-12-18T14:22Z Stage 9 (overlays) on kit/t161-9: overlays.tsx split into tooltip.tsx, popover.tsx and dialog.tsx.
  - Renamed: Tooltip defaultOpen -> isInitiallyOpen; Dialog confirmDisabled -> isConfirmDisabled, destructive -> isDestructive, wide -> isWide.
  - One forced word in apps/canvas/examples/tsx/deleteConfirmation.tsx (coordinator, option A). The toolbar header comment no longer shows a ToolbarGroup (now JoinedButtons, as the Files toolbar does).
  - Uncontrolled forms renamed so far, an open naming point for the owner: Switch and Checkbox isInitiallyChecked (stage 2), Tooltip isInitiallyOpen (stage 9);
  - menus' defaultOpen (Menu, Select boolean; MenuBar a string) come in stage 10.
- 2026-12-18T14:41Z Stage 8 is proven on main's run 50314121402 (on 9e055d2f): passed, both architectures and the macOS compile.
- 2026-12-18T15:02Z Stage 9 run 50318374213 on kit/t161-9 (dc3bf91b, merged with main) passed: build, unit and pictures, conformance, both behaviour shards. Locally: tsc clean, unit 31/31, examples 8/8;
  - behaviour parts run apart and timed on the build machine: main 144 s (135 pass), menus+desktop+tables 231 s (159 pass), prototypes+lists+fade 448 s (305 pass), no failure;
  - main, menus, desktop and tables are one python process under a 300 s limit, so together (about 375 s) they exceed it there.
  - Pictures 645/648 identical (the others the motion loops), trees the same but the loops; conformance scroll-bar, lists and first-frame (112) pass. No .rs example changed.
  - Ready for the coordinator.
- 2026-12-18T15:03Z Stage 9 (tooltip, popover, dialog) landed on main as c43eb7b0 (run 50318374213 read: arm64 green; merged tree type-checked, structure test 4 of 4). The canvas and the Tasks app stayed up.
  - Noted from the agent's timings: on the laptop's build machine the behaviour parts main, menus, desktop and tables need about 375 s in the one process that has a 300 s limit, so they are run apart there;
  - the workflow splits them across shards and is not affected.
- 2026-12-18T15:05Z For stage 12 (Button): MenuTriggerProps (menu.tsx) keeps Button's PressableProps names (onPress, onTrack, open, popup, testID) because every caller spreads it onto a Button or IconButton (trigger={(t) => <Button {...t}>…});
  - its bare 'open' is renamed with PressableProps in stage 12, and menu.tsx stays on the not-converted list until then (in place of menus.tsx).
  - Stage 12's report also proposes, without changing it, how a menu could hand its trigger over without a spread (for example a trigger element the menu renders and adds its handlers to).
- 2026-12-18T15:08Z Stage 10 (menus) on kit/t161-10:
  - menus.tsx split into menu.tsx (Menu, MenuTriggerProps), menuBar.tsx, contextMenu.tsx, select.tsx, the shared list menuList.tsx (MenuList, the highlight, keys, submenus and safe triangle, unchanged but for names),
  - menu-hold.ts (useHold, useAnchorKey, the held press's handle) and menu-entry.ts (MenuEntry, MENU_SIZE, the submenu timings).
  - MenuEntry's disabled, checked, destructive and SelectOption's disabled are isDisabled, isChecked, isDestructive;
  - Menu's and Select's boolean defaultOpen is isInitiallyOpen (MenuBar's defaultOpen is a title and keeps its name);
  - Select names its own props (isDisabled, forceState, testID) instead of extending PressableProps.
  - Forced lines: apps/prototypes/desktop/menus.ts (23), apps/canvas/examples/tsx/editMenus.tsx (1), apps/tasks NewTask (1).
  - Uncontrolled forms renamed so far: Switch and Checkbox isInitiallyChecked, Tooltip, Menu and Select isInitiallyOpen. tsc clean, unit 31/31; menu.tsx stays on the list only for MenuTriggerProps.open.
- 2026-12-18T15:32Z Stage 10 checks on the build machine: behaviour parts apart, all passing: main 135 (144 s), menus alone 43 (114 s; 43 on main's tree too, 116 s), desktop+tables 116 (122 s), prototypes+lists+fade 305 (451 s).
  - Pictures 643/648 identical: the 4 others are the menus code example (its shown source reads isDestructive) and 1 of the loops entry; trees 322/324, the 2 others the loops.
  - Style conformance 700/700 and 67 components; conformance scroll-bar, lists, first-frame 112, 0 failed. Pushed kit/t161-10 (dbfa1982, merged with main as 816a03ef).
- 2026-12-18T15:42Z Main's run 50322059254 on stage 9 (c43eb7b0) failed in one check only, arm64 conformance's first-frame.entries, on the overlay compare entry of T194 (a late change of the whole picture in 1 sample of 3), which stage 9 does not touch;
  - filed as its own task. Everything else passed, x86_64 and the macOS compile included.
  - Stage 9 is judged again on the next run on main.
- 2026-12-18T15:51Z Stage 10 run 50327464493 passed (build, unit-pictures, conformance, behaviour shards 1 and 2, all arm64). Ready for the coordinator.
- 2026-12-18T15:52Z Stage 10 (the menus) landed on main as 47b8a7af (run 50327464493 read: arm64 green; merged tree type-checked, structure test 4 of 4). The canvas and the Tasks app stayed up.
  - On the Mac's renderer, the six Menu and Select entries in light and dark (12 pictures) are byte-identical to those rendered before the stage.
- 2026-12-18T15:55Z Stage 11 on kit/t161-11: preview.tsx (Preview as FC, sections); packages/react TemplateList, VirtualList, WebView renamed templateList.tsx, virtualList.tsx, webView.tsx.
  - Props renamed: TemplateList and VirtualList scrollBar -> hasScrollBar, TemplateList followEnd -> shouldFollowEnd (forced line in apps/prototypes/messages), WebView transparent -> isTransparent, WebViewState.loading -> isLoading (forced lines in apps/web-demo).
  - WebView names its own props (src, isTransparent, label, className, style, testID, ref as a prop, three handlers) instead of taking every host prop through a spread; listed in docs/web-view.md.
  - The structure check now accepts, as agreed, a forwarded className={className} on a host element under packages/react only, and a memoised generic component written exactly memo(NameBody) as typeof NameBody;
  - each has self-tests. Variants.tsx left for the last stage. tsc clean, unit 31 + react 2.
- 2026-12-18T16:11Z Stages 9 and 10 are proven on main's run 50331324573 (on 47b8a7af, which holds both): passed, both architectures and the macOS compile;
  - the first-frame check that failed once on stage 9's own run passed here (its cause is T199's to find).
- 2026-12-18T16:18Z Stage 11 checks on the build machine: behaviour parts apart all passing: main 135 (143 s), menus 43 (114 s), desktop+tables 116 (122 s), prototypes+lists+fade 305 (447 s; of which lists 111, fade 38).
  - Conformance: lists 4, scroll-bar 25, first-frame 112, 0 failed. Pictures 647/648 (the other the loops entry), trees 322/324 (the loops).
  - Style conformance 700/700, 67 components. A first attempt failed on missing font files in the build machine's copy, removed by an rsync of mine; restored and rerun.
  - The web demo has no automated check (it needs the engine on macOS): it is type-checked only. Pushed kit/t161-11 (73d3bdcc, merged with main as 302a0d8c).
- 2026-12-18T16:34Z Stage 11 run 50331948111? failed in conformance lists.follow-end: the test app is TSX inside tests/conformance/run.py, which no type check reads, and still passed followEnd to TemplateList (renamed shouldFollowEnd), so the list did not follow its end.
  - My local conformance run had not included that part (list-place). Fixed the one line (and a mention in patches/rune/README.md); no other renamed prop of this stage appears in untyped sources.
  - Rerunning list-place, lists, mac-list, sidebar, motion, one-pass locally before pushing again.
- 2026-12-18T16:35Z Correction to the line above: the failed stage 11 run is 50336294792.
- 2026-12-18T16:36Z Stage 11 fix: the follow-end app in tests/conformance/run.py now passes shouldFollowEnd.
  - Local conformance list-place, lists, sidebar, motion, one-pass: 35 checks passing, lists.follow-end among them (mac-list not judged locally: its tool is stubbed on the build machine, as in every stage).
  - Pushed 655ee0ca, merged with main as 8aa8810c.
- 2026-12-18T16:54Z Stage 11 run 50339906672 passed (build, unit-pictures, conformance, behaviour shards 1 and 2, all arm64). Ready for the coordinator.
- 2026-12-18T16:56Z Stage 11 (the renderer's lists and web view, and the components' preview) landed on main as ea3e99c0 (run 50339906672 read: arm64 green; merged tree type-checked, the web demo included; structure test 4 of 4).
  - The canvas and the Tasks app stayed up. Rendered from main on the Mac's renderer and read: the Messages window opens at the end of its thread (the list's shouldFollowEnd), the 10,000-row table draws.
  - Not run anywhere: the web demo itself (no automated check; type-checked only), so the web view's narrower props are proven by types alone.
- 2026-12-18T16:56Z For the next agent: at the start of stage 11 I synced my worktree's kit folder into the build machine's copy (kit, in the folder t161 under the build machine's home) with a plain rsync -a --delete that did not exclude fonts/files.
  - That deleted the untracked font files kit/fonts/fetch.sh had put there, and the behaviour and conformance suites then refused to start.
  - The sync script used everywhere else excludes node_modules, target, build and fonts/files; never rsync with --delete into a folder you did not create, and exclude those four when syncing kit.
- 2026-12-18T17:00Z Stage 12 proposal, not a change (as asked): handing a menu its trigger without a spread.
  - Today a caller writes trigger={(t) => <Button {...t}>Edit</Button>}, spreading MenuTriggerProps (isOpen, popup, testID, onPress, onTrack) onto the button, which the rules forbid.
  - Proposed: the menu provides those through a context, as JoinedButtons gives its members their place (joined-context.ts).
  - Button and IconButton read it when they have no isOpen, popup or handlers of their own, so a caller writes <Menu label="Edit" entries={…} trigger={<Button>Edit</Button>} />, and a custom trigger (a menu bar's title) calls a hook, useMenuTrigger(), and passes its fields to pressable() by name.
  - Cost: what a developer writes changes at every menu (about a dozen places today: the Files and Desktop prototypes, the canvas entries, the test apps, one code example);
  - a button outside any menu reads an empty context.
  - A smaller alternative: Menu renders the Button itself from triggerLabel and triggerIcon props (AppKit's pull-down button), with no custom triggers; it covers most uses but not the menu bar.
  - Recommended: the context, with the hook for custom triggers.
  - Also for the record: Button.canvas's 'Base, selected' icon button row passes selected: true, which IconButton never took, so that row draws an unselected button;
  - left as it is (a fix would change its picture).
- 2026-12-18T17:01Z Open points for the owner (kept current): (1) uncontrolled forms' names: Switch and Checkbox isInitiallyChecked; Tooltip, Menu and Select isInitiallyOpen.
  - (2) pressable()'s spread of host props stays the one allowed spread (pressable.ts), and the menu trigger's spread ({...t} onto a button) is the same question;
  - the proposal for the trigger is in the stage 12 log line above.
  - The 'Base, selected' icon button row is fixed as its own commit at the start of stage 13 (it will pass isChecked), the one expected picture change.
- 2026-12-18T17:23Z Stage 12 checks on the build machine: tsc clean, unit 31, examples 8;
  - behaviour parts apart all passing: main 135 (143 s), menus 43 (115 s), desktop+tables 116 (121 s), prototypes+lists+fade 305 (444 s).
  - Pictures 645/648 (the 3 others the loops entry), trees 323/324 (the loops); the buttons code example's picture is unchanged. Style conformance 700/700, 67 components.
  - Conformance scroll-bar, lists, list-place, first-frame, motion, one-pass, sidebar, switch, functional: 75 checks passing, 0 failed (first-frame 112 entries).
  - Pushed kit/t161-12 (82e687b2, merged with main as 0a651af1).
- 2026-12-18T17:23Z Stage 11 is proven on main's run 50343479322 (on ea3e99c0): passed, both architectures and the macOS compile.
- 2026-12-18T17:42Z Stage 12 run 50348777595 passed (build, unit-pictures, conformance, behaviour shards 1 and 2, all arm64). Ready for the coordinator.
- 2026-12-18T17:43Z Stage 12 (the buttons and everything pressable) landed on main as c654da40 (run 50348777595 read: arm64 green; merged tree type-checked, structure test 4 of 4). The canvas and the Tasks app stayed up.
  - On the Mac's renderer, 19 entries in light and dark (the Button entries, the Files windows, the menus, Messages: 38 pictures) rendered from main just before and just after the landing are byte-identical.
- 2026-12-18T17:47Z Open points for the owner, added: (3) an exception to a rule exists only where a measurement requires it, named in the structure test (MEASURED) with its task and an exact count and listed in kit/docs/component-style.md.
  - The first, a departure from 'no class strings in JSX':
  - codeView.tsx's ten plain <text> elements with class strings (its token runs and lines), measured in T148 (a code page's first visit 131 ms with a styled component per run, 40 ms without) and T190 (304 elements instead of 1258 for the smallest example, its switch 29 ms instead of 38).
  - Remaining stages, reordered by size, smallest risk first, as the coordinator asked:
  - apps/web-demo (1 file), the remaining prototypes one folder at a time, apps/canvas/src and entries, apps/canvas/examples, apps/tasks, apps/demo, the library's canvas entries, the test apps and benches, then the last stage.
- 2026-12-18T18:09Z Stage 13 checks on the build machine (before main's T123 merge): tsc clean, unit 31, examples 8;
  - behaviour parts apart all passing: main 135 (143 s), menus 43 (116 s), desktop+tables 116 (120 s), prototypes+lists+fade 305 (448 s).
  - Pictures 644/648: the 4 others are the icon button entry (light and dark at scales 1 and 2), the expected change from the 'Base, selected' fix (commit c0db6f67): that row now draws one rung up in every column, looked at;
  - trees 320/324 (the icon button entry and the loops). Style conformance 700/700, 67 components.
  - Conformance (scroll-bar, lists, list-place, first-frame, motion, one-pass, sidebar, switch, functional) 78 checks passing, 0 failed.
  - After merging main (T123's style resolver split): tsc clean, components unit 31, style unit 26. Pushed kit/t161-13 (07a91d21, merged as fc3a1fb3).
- 2026-12-18T18:24Z Stage 12 is proven on main's run 50354205714 (on 31e8d666, which holds it): passed, both architectures and the macOS compile.
- 2026-12-18T18:28Z Stage 13 run 50357354738 (fc3a1fb3) passed (build, unit-pictures, conformance, behaviour shards 1 and 2, all arm64).
  - Ready for the coordinator; the one expected picture change is the icon button entry (components-icon-button--icon-button, light and dark, scales 1 and 2).
- 2026-12-18T18:30Z Stage 13 (sidebar, search field, code view) landed on main as 78909c4f (run 50357354738 read: arm64 green; merged tree type-checked, structure test 4 of 4).
  - With it every component of the library is converted; what remains is the entries, the apps, the prototypes, the test apps and the canvas's own code (80 files in the agent's plan).
  - The canvas and the Tasks app stayed up. On the Mac's renderer, 39 entries in light and dark and the Tasks app's window, rendered from main just before and just after: 77 pictures byte-identical;
  - the 2 that differ are the icon button entry, read by the coordinator: its 'Base, selected' row now draws the checked fill in every column, the other rows are unchanged.
- 2026-12-18T18:30Z checked: The component library converted: every file to the structure, booleans as predicates, one component a file named after it, Row and Column without gap and align props;
  - every caller updated in the same stage
- 2026-12-18T18:30Z checked: An audit: every component file against every rule, as a table of counts, and a plan in small stages ordered so that files other branches have in flight come last
- 2026-12-18T18:30Z checked:
  - A check in the unit job fails on a file that breaks a rule a machine can judge (the three sections in order, class strings in JSX, bare-adjective booleans in a props interface, spread props, static-property parts, more than one exported component in a file),
  - with a list of files not converted yet that only shrinks
- 2026-12-18T18:35Z Stage 14 widened as asked: web demo (App.tsx into app.tsx and tool.tsx; Tool's disabled into isDisabled), the sidebar-fade, Files (Files.tsx into files.tsx, active into isActive at its five callers) and window animations prototypes, one commit a folder.
  - The structure check now accepts a menu's trigger props spread where they are given (the parameter of a trigger or title function), as it does pressable()'s, while that question is open for the owner;
  - with that, editMenus.tsx passes and leaves the not-converted list. Checks running: type check and unit 31/31 pass; pictures, trees and the prototypes and fade parts under way.
- 2026-12-18T18:43Z Stage 14 pushed on kit/t161-14 (run 50363355158):
  - web demo, sidebar-fade, files, windows, one commit a folder,
  - plus the check's trigger-spread exception tightened as agreed (the trigger or title function's parameter, spread once onto one element; a second spread of it, or a spread of anything else there, refused; self-tests for both) with its line in component-style.md's open points naming the useMenuTrigger() proposal. editMenus.tsx leaves the not-converted list with no code change.
  - Local proof: tsc clean; unit 31/31; examples 8/8;
  - prototypes part 156 pass; fade part 38 pass; pictures 647 of 648 identical (the one that differs is the motion-loops entry at scale 2, never deterministic);
  - trees 324, the same entry alone differs.
- 2026-12-18T18:59Z Stage 14 run 50363355158 passed (arm64: build, unit and pictures, conformance, behaviour shards). Ready to land: kit/t161-14 at 919b1cea.
- 2026-12-18T19:01Z Stage 14 (the web demo, and the sidebar fade, Files and window animation prototypes) landed on main as 480080f8 (run 50363355158 read: arm64 green; merged tree type-checked, structure test 4 of 4).
  - The canvas stayed healthy through the rename of the Files file.
  - On the Mac's renderer, 25 entries in light and dark (Files, the window animations, the sidebar fade, the materials lab, the desktop: 50 pictures) rendered from main just before and just after are byte-identical.
  - Not run anywhere: the web demo (type check and class lists only).
- 2026-12-18T19:02Z Main's run 50361012610 on stage 13 failed with no check failing: a 300 s guard on the first behaviour run, which takes 295 s (T201; fixed on main). Stage 13 is judged on the next run on main.
- 2026-12-18T19:10Z Stage 15 on kit/t161-15 (from main 4985e0fd), one commit a folder:
  - messages (Messages.tsx into messages.tsx, active into isActive),
  - materials (material.tsx into material.ts and poster.tsx; looks.tsx into look-choices.ts, looks.tsx and lookSwitches.tsx; desktop.tsx into desktop.ts and materialsDesktop.tsx; corners.tsx into corners.ts and cornersDesktop.tsx; blur-test and materials canvas files; Looks' focus into hasFocus; MaterialsDesktop's plainChrome, follow, followLimits into hasPlainChrome, shouldFollow, hasFollowLimits),
  - desktop (Desktop.tsx into desktop.tsx, focusedOnly into showsFocusedOnly; screen-corners.tsx into screen-corners.ts and screenMask.tsx), and the five test apps.
  - No prototype is left on the not-converted list. Type check clean, unit 31/31; pictures, trees and the prototypes and fade parts running.
- 2026-12-18T19:18Z Stages 13 and 14 are proven on main's run 50366621741 (on 480080f8, which holds both): passed, both architectures and the macOS compile.
  - (It ran before the guard's fix and passed all the same: the first behaviour run fits its limit on most runners.)
- 2026-12-18T19:36Z Stage 15 checks: prototypes part 156 pass, fade part 38 pass; pictures 647 of 648 identical (motion-loops at scale 2 alone differs, never deterministic), trees 324 with the same entry alone differing;
  - examples 8/8. Merged origin/main (T201's guard and T123 stage 3b). Run 50369734113 passed on arm64 (build, unit and pictures, conformance, both behaviour shards).
  - Ready to land: kit/t161-15 at d5475b1e.
- 2026-12-18T19:38Z Stage 15 (the rest of the prototypes: Messages, the materials lab, the desktop, the prototypes' test apps) landed on main as 5f53f4d2 (run 50369734113 read: 7 arm64 jobs green; merged tree type-checked, structure test 4 of 4).
  - The canvas stayed healthy through the renames. On the Mac's renderer, every prototype and lab entry in light and dark (118 pictures) rendered from main just before and just after is byte-identical.
  - No prototype is left on the not-converted list.
- 2026-12-18T19:54Z Stage 16 on kit/t161-16: four commits, one a folder. apps/tasks (1aa85ccc): Tasks.tsx split into tasks-state.ts, tasksToolbar, tasksBody, tasksView, tasksWindow;
  - marks.ts; Choice done->isDone, TaskList grouped->isGrouped, initialNewTask->isNewTaskInitiallyOpen;
  - tsc clean, app unit 29/29, tasks behaviour part 95 PASS 0 FAIL, tasks.title-bar-window-reported unchanged (titleBar shown/hidden, frameless false, no controls). apps/canvas/src (d58f12db): Canvas, Stage, Agent, Snapshot split one component a file;
  - worker.py, restart.py and the canvas-control conformance now edit entryHost.tsx, canvas.tsx and agentCanvas.tsx for their hot updates. apps/canvas/entries (f6b1621f) and examples (6fb8920f): no shown source changed (tsx/, rust-proposed/, kit-macros examples untouched);
  - page.tsx became example.tsx and examplePage.tsx. Memoised components take the existing memo(NameBody) as typeof NameBody form.
  - Canvas checks and pictures running.
- 2026-12-18T20:02Z Stage 16 checks (build machine, branch against main 8dd7587d): tsc clean; unit 31/31; canvas tests 8/8;
  - canvas-pan 13 PASS; worker 11 PASS 0 FAIL; restart 8 PASS; switches 8 PASS;
  - conformance canvas, canvas-control, fixture-switch, scroll-bar, motion, lists 131 PASS;
  - pan-both not judged locally (needs the scroll_trace tool, a release compile of the renderer; left to the workflow). Pictures 645 of 648 identical;
  - the 3 that differ are Foundations/Motion Loops (scale 1 light and dark, scale 2 dark), whose trees differ only in the spinner's rotated bounds, i.e. the animation's moment.
  - Merged origin/main (T123 stage 9), tsc and unit clean; pushed 728d00ab, run pending.
- 2026-12-18T20:03Z Stage 15 is proven on main's run 50373351994 (on 5f53f4d2): passed, both architectures.
- 2026-12-18T20:19Z Stage 16 run 50377664762: build, behaviour-1, behaviour-2 green (tasks, worker, canvas-pan in their shards);
  - conformance and unit-pictures failed on the runners' network (curl and cargo could not reach github.com at 20:07 UTC), not the change; pictures 0 failed in that job.
  - Re-ran the failed jobs.
- 2026-12-18T20:30Z Stage 16 run 50377664762 green after the re-run of the two jobs the network failed (conformance with pan-both, unit-pictures). Ready to land: kit/t161-16 at 728d00ab.
- 2026-12-18T20:33Z Stage 16 (the Tasks app and the canvas app with its entries and its examples' page) landed on main as a4a44fc5 (run 50377664762 read: 7 arm64 jobs green, two of them on a second attempt after the runners' network refusals of 20:07Z; merged tree type-checked, structure test 4 of 4; the entry paths the Mac scripts and the node side name still exist).
  - Both apps were stopped and reopened on it (canvas rec-56): the canvas healthy with 162 entries; the Tasks app's window report identical (frameless, the three controls at their places).
  - On the Mac's renderer, all 162 entries in light and dark and both apps' own windows, taken just before and just after: 324 pictures byte-identical, the 2 others the motion loops.
  - The Tasks app's window read: the inbox with its 10 items and a question's choices draw as before.
- 2026-12-18T20:34Z Fast refresh note (stage 16): dev mode refreshes .tsx modules only, so editing one of these .ts files while the canvas or the Tasks app runs may bring a full reload instead of a refresh: kit/apps/canvas/src/use-entries.ts, use-stage-zoom.ts, frame-size.ts;
  - kit/apps/tasks/src/tasks-state.ts, marks.ts, choice.ts (Answerer added). Stage 16 landed by the coordinator; starting stage 17 (apps/demo, packages/components/src/*.canvas.tsx) on kit/t161-17.
- 2026-12-18T20:36Z Stage 17 on kit/t161-17 from origin/main db2eb56d. apps/demo committed: ui.tsx split into row, column, button, card, field, label (label.tsx's Label is used nowhere: kept, not removed, no drive-by);
  - screens renamed to lower camel case; itemRow.tsx; Button disabled->isDisabled, TaskRow selected->isSelected. canvas-control conformance and entries/demo.canvas.tsx follow.
  - Not changed, out of scope: tests/bench/hmr.py names src/Basics.tsx and replaces the one-line template 'tiwi.text`text-xl font-semibold text-ink min-w-24`', which is now one utility a line;
  - the bench needs its path (src/basics.tsx) and that edit string updated by whoever owns tests/bench.
- 2026-12-18T20:46Z Stage 17: the library's 17 canvas entry files converted (718d1bef): file names, entry titles, groups, order and note texts unchanged (compared with a script against the originals: same entries, groups and order in all 17, every note and comment kept);
  - tsc clean, analyzer 0 problems in every src/*.canvas.tsx, structure and style tests 11/11;
  - 17 lines off NOT_CONVERTED. tests/bench/hmr.py follows the demo's renames (src/basics.tsx, src/button.tsx; the class, shared-component and variant edits now match the one-utility-a-line text):
  - run once on the build machine, all six kinds found their line once and hot-reloaded, save to frame (ms) class 58/47/49, handler 62/44/55 (handler took effect: +2), new-state 59/61/43 (state reset, as a new hook does), shared-component 47/53/49, variant 42/58/44, theme-token 95/110/108;
  - the sources were restored byte for byte. docs/records/component-structure-audit.md still names the old files: a dated record, left as written.
- 2026-12-18T20:58Z Stage 17 checks, on the build machine, after merging main (reorganization stage 8, merged cleanly; no old demo path in the split conformance files): tsc clean; unit 31/31; canvas examples 8/8;
  - behaviour canvas-pan 13, worker 11, restart 8, switches 8, no failures;
  - conformance (every group but pan-both, single and clean-install) 168 PASS, 2 FAIL: mac-list and scroll-replay, both reading the release scroll-trace tool that this harness replaces with /bin/true (as pan-both before), left to the workflow;
  - pictures 647/648 identical at scales 1 and 2 against main, the one that differs is Foundations/Motion Loops (the animation, as every stage), trees 323/324 the same, the other being Loops.
- 2026-12-18T21:12Z Stage 16 is proven on main's run 50383719277 (on 9d3d1e43, which also holds reorganization stage 8): passed, both architectures.
- 2026-12-18T21:16Z Stage 17 pushed (kit/t161-17 at 6a3bbf1c, main merged): run 50387086335 green on arm64 (x86_64 and macOS not asked for: nothing architecture-specific, no Rust). Behaviour 871 PASS 0 FAIL in 2 shards;
  - tasks 95; worker 11; conformance 212 PASS 0 FAIL 1 KNOWN (mac-list and scroll-replay pass there, with the real scroll-trace tool);
  - clean-install snapshots 162 entries, 0 failed. Ready for the coordinator.
  - Next: stage 18.
- 2026-12-18T21:19Z Stage 17 (the demo app and the library's seventeen canvas entry files) landed on main as 013e5f83 (run 50387086335 read: 7 arm64 jobs green; merged tree type-checked, structure test 4 of 4).
  - The canvas stayed healthy with no restart; its live entry list is identical before and after (162 lines, same order).
  - On the Mac's renderer, all 162 entries in light and dark taken just before and just after: 322 pictures byte-identical and 161 trees, the others the motion loops.
- 2026-12-18T21:19Z Stage 18 started on kit/t161-18 from origin/main 6b2ccb85: 11 files left (Variants.tsx, test/app caret, desktop, fade, lists, main, menus, tables; test/perf/main.tsx; tests/bench onepass and threads main.tsx), 193 problems;
  - then the demo's unused Label, the examples note, and the style doc's end state.
  - The conformance runner's inline TSX apps are outside the structure check (OUT_OF_SCOPE: tests/conformance/), so they are left as they are.
- 2026-12-18T21:41Z Stage 18 committed on kit/t161-18 (6 commits, one a folder): variants.tsx (renamed from Variants.tsx, its spread gone), the 7 test apps, test/perf/main.tsx, the two bench apps, the demo's unused Label removed, the examples' note on props, the style doc's end state;
  - NOT_CONVERTED and its staleness test removed. Local checks against origin/main: tsc clean;
  - unit 30/30 (one test fewer: the list's own); examples 8/8; behaviour main,menus,tables,lists,desktop,caret,fade 487 PASS 0 FAIL 0 UNJUDGED;
  - worker 11; conformance one-pass, no-async-load, canvas 6 PASS; pictures 645/648 identical (the 3 others the motion loops);
  - trees the same but the loops and code-examples/overview, whose note text changed as asked.
- 2026-12-18T21:42Z Stage 17 is proven on main's run 50390411639 (on 013e5f83): passed, both architectures.
- 2026-12-18T22:07Z Stage 18 pushed (kit/t161-18 at 7ab2a407, from origin/main 6b2ccb85; main's later commits touch nothing under kit/): run 50394813279 green on arm64. Behaviour 871 PASS 0 FAIL in 2 shards (as main);
  - conformance 212 PASS 0 FAIL 1 KNOWN (as main);
  - tasks 95; worker 11. The mount bench (test/perf.sh, its boxes now named Tiwi views), 3 runs each before and after on the build machine: boxes 55/72/73 ms before, 79/78/62 after (React render 9.5/16.2/17.1 against 20.8/20.1/17.1 ms);
  - controls 52/90/90 against 91/105/91: within the run-to-run spread, noted because the boxes are the plain baseline.
  - Final tally (the analyzer, in scope, tests/conformance and Tiwi's own tests left out): 165 files, every one passing (codeView.tsx under its measured exception);
  - 1215 named Tiwi styles and 10 class strings in JSX (the code view's measured ten), against 476 and 863 in the audit (117 files, 114 of them listed then).
  - Ready for the coordinator; T161's conversion is complete.
- 2026-12-18T22:10Z Stage 18, the last (the seven test apps, the mount bench, the two bench apps, variants.tsx, the demo's unused Label removed, the not-converted list and its section gone),
  - landed on main as 94bff507 (run 50394813279 read: 7 arm64 jobs green, 871 behaviour passes and 212 conformance passes with 1 known, as on main; merged tree type-checked, structure test 3 of 3 now that the list's own test is gone).
  - The canvas stayed healthy; on the Mac's renderer all 162 entries in light and dark are byte-identical before and after, bar the motion loops.
  - End state, from the agent's count: 165 files in scope, all passing with no list of exceptions by file; 1,215 named styles (476 at the audit);
  - 10 class strings in JSX (863), the code view's measured ten.
  - The mount bench's 'boxes' baseline is now made of named views: 55/72/73 ms before, 79/78/62 after, within its spread; whoever reads that bench should know.
- 2026-12-18T22:10Z asked: The conversion is finished: 165 files, all passing the structure check, with no list of exceptions left. Three points are yours (kit/docs/component-style.md, 'Open, for the owner').
  - 1. Uncontrolled props: a starting value that a component then keeps on its own is named defaultValue, and a starting boolean isInitiallyOpen or isInitiallyChecked. Those names are mine.
  - 2. Two spreads remain against the no-spread rule: {...pressable(...)} inside the library's own buttons, and a menu's trigger, which app code writes: trigger={t => <Button {...t}>}.
  - My proposal: a useMenuTrigger() hook that the button reads, so app code spreads nothing; pressable's stays, inside the library only.
  - 3. The code view keeps ten plain text elements with class strings, because named styles made a code page slower (first visit 131 ms against 40 ms).
  - (1: All three as recommended: keep the names, build useMenuTrigger(), keep the code view's exception; 2: As recommended, but no uncontrolled forms at all: every component is controlled by its parent; 3: As recommended, but leave the menu trigger's spread as it is)
- 2026-12-18T22:10Z Clean-up: the build machine's scratch tree (~/t161 on rouge-de-ts: the before/after copies of kit with their node_modules and compiled module, the pictures and the check logs) removed, 5.3 GB;
  - a bench result file there (8 KB) removed; no process or session of mine left running.
  - On the Mac, the stage scratch folder under the gitignored build/ (11 MB: the main archives, run logs, the pictures script) removed. Nothing of T161 remains on the build machine.
  - Left: this agent's worktree and its branches kit/t161-17 and kit/t161-18 (both merged), for the coordinator to remove.
- 2026-12-18T22:42Z Stage 18, the last, is proven on main's run 50398722707 (on 94bff507): passed, both architectures. The task stays open only for the owner's answer on its three open points.
- 2026-12-21T02:07Z reworded: The conversion is finished: 165 files, all passing the structure check, with no list of exceptions left. Three points are yours (kit/docs/component-style.md, 'Open, for the owner').
  - (1) Uncontrolled props: a starting value that a component then keeps on its own is named defaultValue, and a starting boolean isInitiallyOpen or isInitiallyChecked. Those names are mine.
  - (2) Two spreads remain against the no-spread rule: {...pressable(...)} inside the library's own buttons, and a menu's trigger, which app code writes: trigger={t => <Button {...t}>}.
  - My proposal: a useMenuTrigger() hook that the button reads, so app code spreads nothing; pressable's stays, inside the library only.
  - (3) The code view keeps ten plain text elements with class strings, because named styles made a code page slower (first visit 131 ms against 40 ms).
  - (1: All three as recommended: keep the names, build useMenuTrigger(), keep the code view's exception; 2: As recommended, but no uncontrolled forms at all: every component is controlled by its parent; 3: As recommended, but leave the menu trigger's spread as it is)
- 2026-12-21T03:15Z answered: 1. Yes. 2. Give me an actual example of both. 3. Ok sure. In general, let's also keep the idea of having the business logic in hooks that can be mocked, like in [the reference app].
  - This makes it possible to easily show even complex apps on canvas with fake data by just mocking the controller hooks but keeping 100% of the UI logic. Feel free to look at [the reference app] for inspiration.
  - Let's also make sure to write good guidelines for everything in docs so that agents can in the future review new additions against these.
- 2026-12-21T03:17Z asked: Point (1), the names for uncontrolled props, and point (3), the code view's exception: both settled as you answered.
  - Here are the actual examples you asked for on point (2), the two spreads that remain. Spread A: a menu's trigger, which APP code writes.
  - Today: <Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={(props) => <Button {...props}>Edit</Button>} /> The menu hands the app a bag of props (the handler that opens it, whether it is open, the popup kind, a test id) and the app must spread the bag onto its button.
  - Forget the spread and the menu never opens.
  - Proposed, with a useMenuTrigger() hook that our Button and IconButton read by themselves: <Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={<Button>Edit</Button>} /> The app writes an ordinary button.
  - An app that makes its own kind of trigger calls the hook and passes each prop by name: const trigger = useMenuTrigger(); return <Chip isOpen={trigger.isOpen} onPress={trigger.onPress}>Filters</Chip>;
  - Spread B: inside the LIBRARY only, never in app code.
  - Every pressable control (button, icon button, checkbox, joined member) builds its accessibility and press props with one helper and spreads the result onto its own element.
  - In button.tsx today: const host = pressable(press, forced);
  - return ( <ButtonFrame $variant={variant} style={controlStyle(m)} {...host}> The helper returns about ten props (role, name, pressed, disabled, open, the press handlers, focus). Without the spread, each of the four controls would list those ten by hand, and a new one added to the helper would have to be added in four places. My recommendation: change A (app code then spreads nothing), keep B as the one exception, inside the library only. (1: Change A to the hook, keep B inside the library (recommended); 2: Change A to the hook, and remove B too: each control lists the props by name; 3: Leave both as they are; 4: Something else (I'll write it))
- 2026-12-21T03:17Z The owner, 2026-12-21: (1) the names for uncontrolled props: yes;
  - (3) the code view's exception: 'Ok sure';
  - (2) 'Give me an actual example of both': asked again with the real code of each spread, today and proposed.
  - Their general point (logic in controller hooks that can be mocked; guidelines in docs that a review can use) is task T287.
- 2026-12-21T04:17Z The owner's answer named the reference app; the name is replaced by '[the reference app]' in this file and in T022 (the repository is public; the earlier commits keep it, history is not rewritten).
- 2026-12-21T04:33Z answered: option 4 (Something else (I'll write it)); Could we build a standard "pressable context" that menus use (but that could be used for other things) and we replace pressable with a usePressable.
  - This way we only keep the B spread, and all the core components by default support a parent wanting to inject things.
- 2026-12-21T04:33Z Owner, 2026-12-21, on the two spreads: 'Could we build a standard "pressable context" that menus use (but that could be used for other things) and we replace pressable with a usePressable. This way we only keep the B spread, and all the core components by default support a parent wanting to inject things.'
  - The coordinator's reading: a context that a parent (a menu for its trigger, later a tooltip, a popover, a group) fills with press and accessibility props; the library's pressable controls read it through one hook, usePressable, which replaces the pressable() helper and merges the parent's props with the control's own; the spread of that hook's result onto the control's own element stays, inside the library only; app code spreads nothing.
  - Given to the agent that wrote the app-structure rules, on branch kit/t161-pressable.
- 2026-12-21T04:33Z started
- 2026-12-21T04:40Z Stage 1 on kit/t161-pressable (from main 3420317a):
  - PressableContext and usePressable in pressable.ts. Button, IconButton, Checkbox and the joined member call the hook; each provides nothing to its own children.
  - Menu and CommandMenu take their trigger as an element and provide the press, open state, popup kind and key around it. The 11 call sites (test apps, overlays entry, two shown examples, lock screen, Files) now pass a plain button.
  - The structure check accepts the hook's result spread in packages/ only, and the menu bar's title spread until stage 2.
  - Remote machine: type check clean; pressable.test.mjs 7 of 7 pass, and each case seen failing when its rule is broken (no reset in Button; parent's press first; a disabled control still pressing; own popup and key winning; a menu that gives nothing); structure tests 5 of 5.
  - Pushed for the workflow run.
- 2026-12-21T04:41Z The stage 1 push started no workflow run (its last commit only touched a README, and the earlier ones were marked [skip ci]); started the arm64 run by hand (workflow_dispatch, no x86_64 or macOS).
- 2026-12-21T05:12Z Stage 1 workflow run 50729842899 (34ce3dbd) passed on arm64: build, unit-pictures, conformance, both behaviour shards.
  - Pictures: all 922 arm64 pictures byte-identical to main's run 50728856256 (527f969b, the same kit tree as this branch's base).
- 2026-12-21T05:13Z Stage 1 of the pressable context is green on its branch (34ce3dbd, run 50729842899, arm64; every picture identical to main's): the context and usePressable, with Button, IconButton, the joined member and Checkbox calling it, and Menu taking an ordinary button as its trigger.
  - Merge rule: the control's own handler first, then the parent's; disabled by either side fires neither; open by either side shows as open; the parent's popup relation wins; name and role stay the control's.
  - Coordinator's ruling for app code on its own elements: a library element, Pressable, holds the one spread and takes a look like Row and Column do, so app code neither spreads nor lists props. Stage 2 carries it; both stages land together.
- 2026-12-21T05:17Z Stage 2 and the docs pushed on kit/t161-pressable (head 82e65533); workflow run 50734049375 started by hand.
  - Switch, the radio group's options, the segmented control's segments and Select's trigger call usePressable; the two groups give nothing to their options. Link takes the hook's result by name.
  - MenuBar and CommandMenuBar give each title what it needs through the context: title={(m) => <Button>{m.title}</Button>}. MenuTriggerProps and pressable() are removed.
  - A Pressable element (pressable.tsx; the hook moved to usePressable.ts; the shared props are now PressableControlProps). The six app sites start from tiwi(Pressable): the desktop's menu titles, clock, dock and task buttons, the notification card, and the lock screen's tiles. The menu title's open look became open: classes.
  - The structure check accepts only the spread of usePressable's result, in packages/.
  - Draft D212, and updates to component-style, the review checklist, the commands doc, the examples note and the components README.
  - Remote machine: type check clean; pressable.test.mjs 11 of 11 and structure 5 of 5. The group check and the menu bar check each seen failing when their rule is broken.
- 2026-12-21T05:44Z Workflow run 50734049375 on 82e65533 (branch head) passed on arm64: build, unit-pictures, conformance, both behaviour shards.
  - All 922 arm64 pictures are byte-identical to main's run 50728856256 (527f969b, the same kit tree as this branch's base).
  - That includes the desktop's open menu titles, now drawn with open: classes, the lock screen tiles and the notification cards.
  - Stages 1 and 2 plus the docs and draft D212 are ready for the coordinator. Not marked done.
- 2026-12-21T05:45Z Landed on main (signed, cd92f5df) from 82e65533; run 50734049375 read by the coordinator's agent report and its head checked: green on arm64, all 922 pictures identical to main's. D212 is in the indexes, the working rules (the Components section) and spec 13 (21df7c7b).
  - Left open, in D212: the Rust proposals still show a trigger taking props; whether Pressable should take an arrangement (the notification card's body writes Row's classes itself).
- 2026-12-21T05:45Z checked: The apps, the prototypes and the canvas's own code converted; the list of files not converted yet is empty and the section 'Not converted yet' is removed from the rules
- 2026-12-21T05:45Z checked: Each stage proven: the pictures of every entry identical before and after, the behaviour checks unchanged and passing; each workflow run read by the coordinator; landed on main
- 2026-12-21T05:45Z done

## Result

Every component, app, prototype and canvas file is in the one structure (D94), checked in the unit job with no file left on the not-converted list, and the two spreads the owner was asked about are settled as the owner chose (D212):

- one pressable context that every library control reads through usePressable; a menu's trigger is an ordinary button, and app code spreads nothing;
- the one spread left is a library control's own element taking the hook's result; an app's own pressable element starts from Pressable.

On main (cd92f5df, with the rule lines in 21df7c7b). The coordinator rendered the menu bar entry from main: a title opens its menu with its open look. All 922 pictures were identical before and after on the branch's run.

Left open in D212: the Rust proposals still show a trigger taking props.

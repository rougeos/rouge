---
id: T094
title: A command system: commands declared once, with their shortcuts, that menus are built from
status: done
owner: commands agent
area: kit
created: 2026-12-17
updated: 2026-12-22T10:48Z
---

## Goal

The owner, 2026-12-17: "we'll need a command system similar to what was built for [the reference app] so that we can easily declare shortcut mappings and populate menus based on that."

An app declares its commands once (an id, a title, a shortcut per platform, when it is enabled or ticked, what it does);

key handling, the menu bar, context menus and anything else that lists actions are built from those declarations, so a shortcut and its menu item cannot disagree.

It is also the natural source for what an app publishes to the shell's global menu bar (D80), and the declared-menu fallback for apps that publish nothing (T083) is the same idea seen from outside.

Today the pieces are separate:
- the desktop prototype's menus come from one definition of its own,
- components show shortcuts in the platform's notation,
- and each prototype handles its keys by hand (the Files prototype's gaps against Finder are in T081).

## Choice

The command system is on main and in your canvas: Code examples / Commands shows it live with the TSX and the proposed Rust side by side (kit/docs/commands.md has the whole design).

Commands are declared once (an id, a title, optionally a typed input); one shortcut table gives every command its keys per platform, and the type checker names a command with no entry;
handlers register in scopes that follow the React tree; the menu bar, context menus and command buttons are built from the same declarations.

The Files prototype runs on it.

Three choices are yours; the options here are the recommended set and the main alternatives, and a note can change any one of them.
(1) What a developer writes: as built (shortcuts in one table apart from the declarations), or the shortcut beside each declaration.
(2) Two enabled handlers for one command at the same depth: throw in development, and in a release log it and show the command disabled (recommended), or log everywhere, or throw everywhere.
(3) Ids: lower-case dotted ('file.new-folder') as built, or with the app's id in front, or camelCase parts.

1. As built, with the recommended handling of two handlers (throw in development, disabled in release), dotted ids
2. The same, but a command's shortcut written beside its declaration instead of in one table
3. The same, but ids carry the app's id in front (for a shared namespace in the shell)
4. I will answer the three points in a note

## Answer

- 2026-12-22T07:33Z wrote: 1. Shortcuts separate from declarations: yes. 2. Yes let's throw in dev. Do we have a scope system to help with that? (Same multi panel each with possible focus that Studio has). 3. lower case dotted is fine, but let's use camelCase for the other parts file.newFolder.

## Done when

- [x] The reference app's command system studied (read only) and what we take from it written down, without its source or names in tracked files.
- [x] A design in spec 13: how a command is declared in TSX and in Rust, shortcuts per platform, enabled and ticked state, scopes (app, window, focused element), how menus and context menus are built from it, and how it reaches the shell's menu bar;
  - put to the owner where it has choices that are theirs.
- [ ] Built in the framework with checks, and the Files, Messages and desktop prototypes and the Tasks app moved onto it.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T23:00Z assigned: commands agent
- 2026-12-18T23:00Z started
- 2026-12-18T23:00Z Started, as the next brick of specs/kit-plan.md (what an app is written with).
  - The coordinator read the reference app's command system (read only) and gave the agent its behaviour as the model: a command is a declaration (id, localizable title, optional typed input);
  - behaviour is registered by the part of the interface on screen, in a tree of scopes that can be disabled or modal;
  - dispatch from a control walks up from its scope, dispatch from a key or the menu bar takes the deepest active handler, and two at the same depth is a loud error;
  - shortcuts live in one table keyed by command, with a macOS variant and a 'primary' modifier; controls and menus read a command and never repeat it;
  - platform roles stand in where nothing handles a command. First item of 'Done when' is met by that reading; nothing of the reference app's names or source is in a tracked file.
  - Order given: a design in kit/docs/commands.md with the owner's choices, the core in its own package with unit tests, the Files prototype as the proof, a code example page in the canvas.
- 2026-12-18T23:00Z checked: The reference app's command system studied (read only) and what we take from it written down, without its source or names in tracked files.
- 2026-12-18T23:04Z Read: the menus (menu, menuBar, contextMenu, menuList, menu-entry), the shortcut notation, button, icon button, tooltip;
  - how keys reach an app (a focused element's keys claim a key with every modifier; the rest arrive as the window-level key event, which the renderer never consumes today);
  - the Files prototype (window keys by hand in a key listener, Command-Up and Down through the table's own key handler, menus by value through menuRef) and the desktop prototype's menus.ts.
  - Checked in the renderer's own key routing:
  - a focused text field keeps plain characters, the editing keys and the edit chords (Command-A, Z, the selection's C and X, V to the paste target, Y elsewhere than macOS, B I U in rich text)
  - and passes every other Command or Control chord on to the window, which is the macOS behaviour the design wants.
  - Branch kit/t094 made from origin/main.
- 2026-12-18T23:04Z Design outline, for the coordinator before the large part of the building (kit/docs/commands.md will hold it whole): (1) A new package @rouge-kit/commands between @rouge-kit/react and the component library, naming no renderer.
  - A command is a declaration in one module per app: command("file.new-folder", { title: "New Folder" }), command<{ place: Place }>("go.place", ...) for a typed input; no behaviour.
  - Titles are read through one function, so the D95 conversion is one edit per title.
  - (2) Shortcuts in one table beside it, keyed by command id and checked by the types to name every command (a stroke, a list, { default, mac }, or "none" on purpose), and a second table of alternates.
  - A stroke is "Primary+Shift+N" or an object: Primary is Command on macOS and Control elsewhere; Ctrl, Alt, Shift, Meta; the key by character or physical key; down or up; whether it repeats.
  - (3) Scopes by React context: <CommandWindow> (one registry a window, with the tables; it listens to the window's keys), <CommandScope isDisabled isModal> for a part of it;
  - useCommandHandler(command, handler, { isEnabled, isChecked }) registers in the nearest scope and goes on unmount. Dispatch from a control walks up from its scope to the first enabled handler;
  - from a key or the menu bar the deepest active scope wins; two enabled handlers at one depth throw and log, never settled by order.
  - A key: every binding that matches and whose command has an enabled handler is collected; more than one command is an error; else dispatched, and consumed only then.
  - (4) Controls read a command: useCommand(command) gives title, shortcut for this platform, isEnabled, isChecked, invoke;
  - CommandButton, CommandIconButton (tooltip shows the shortcut) and CommandMenuItem-like entries are thin.
  - (5) Menus are data: a tree of command items, submenus, separators and roles (cut, copy, paste, select all, undo, redo, quit, minimize, ...); a role stands in only where nothing handles its command.
  - CommandMenuBar and CommandContextMenu build the existing MenuBar and ContextMenu from the tree and the registry, which tells them when it changed.
  - (6) The registry publishes its state (commands, state, shortcuts, menu tree) to the core in the commit's batch;
  - the inspect interface answers {op: commands} from it, so a check asks what Command-N does without sending keys;
  - the same publication is what a global menu bar drawn by the shell would read (D80), and what the T083 fallback declares from outside.
  - (7) Rust: the same declarations, table, scope and hooks with the Rust interface's names, written as proposed code (no Rust runtime exists).
  - (8) Text fields: plain characters and editing keys stay the field's; every other chord with Command (Control elsewhere) reaches commands, as on macOS.
  - Gaps to state: a focused list claims its keys with every modifier (Command-Up in a focused sidebar does not reach the window); key up, repeat and physical keys are not in our key events yet;
  - consuming a key is decided in JavaScript, after the renderer's own defaults ran.
  - Owner's choices will close the doc: the modifier's name (Primary or the components' existing Mod), whether two handlers at one depth throw or only log in a release, whether a role item with no handler is shown disabled or hidden, and the ids' form.
- 2026-12-18T23:13Z Coordinator, on the outline: go ahead. The modifier keeps the shortcut notation's existing word (Mod), one notation and parser in the framework;
  - an item nothing handles is shown disabled, never hidden (D63, not an owner's choice);
  - a focused list claiming every chord is a framework fault to fix at its source in this branch, with a check, or as a proposed patch if it is in the renderer;
  - the design says what app-level commands (Quit, Settings, with no window on macOS) and a window that is not the key window do; the Rust page says what exists today and what is proposed.
- 2026-12-18T23:24Z Coordinator's points applied: one notation, Mod, in @rouge-kit/commands (parser moved from components); a disabled-never-hidden item;
  - a focused element now claims only the chords it names (core props::claims_key, used by the backend; no renderer patch needed).
  - Command controls and menus built in components; Files moved onto commands (keys, toolbar, the desktop's menu bar, a table context menu); kit/docs/commands.md and the canvas page written.
  - Remote quick run 20261218-232026-9364 passed commands 25/25, prototypes 27/27, core protocol 10/10, components 26/27 (a style-name rule, fixed);
  - the remote machine then became unreachable, so the proof goes to the workflow on kit/t094.
- 2026-12-18T23:45Z Workflow run 50410001348 (5f24a32a): every behaviour and conformance job passed on arm64 and x86_64, including the new checks files.commands-inspect-then-press, files.commands-mod-up-in-sidebar, files.commands-chord-from-field and the desktop menu checks;
  - snapshots 588 passed; unit-pictures failed on one structure rule (the example file's name);
  - renamed and pushed again.
- 2026-12-19T00:03Z Workflow run 50412739152 (ef0671e2) passed on arm64:
  - unit-pictures (commands 25/25, components 27/27, prototypes 27/27, canvas-app 8/8; snapshots 588 PASS; style conformance 2), conformance, behaviour-1
  - and -2 (new checks files.commands-inspect-then-press, files.commands-mod-up-in-sidebar, files.commands-chord-from-field pass; the list, table and desktop menu checks unchanged), macOS compile. x86_64 green except behaviour-2 still running when read.
  - Work finished on kit/t094; ready for the coordinator's review.
- 2026-12-19T00:04Z Coordinator: report read (branch kit/t094 at ef0671e2, run 50412739152 green on arm64 and the macOS compile). The TSX example read.
  - Asked before landing: alternates optional in defineShortcuts; a command's input required and typed in its handler;
  - the trigger's spread props named in the open choices as inherited from the menus (one of T161's open points);
  - main merged (four prototypes, textInput's claimed keys, the core's line scale) and the launcher's and app grid's key handling run against the narrower key claim; one run on the merged head.
  - The owner's three choices (what a developer writes, two handlers at one depth in a release, the ids' form) go to the inbox when it is on main and the canvas page can be read.
- 2026-12-19T00:07Z Coordinator's three points: alternates are an optional third argument (omitted in the example);
  - a command with an input runs only with it, typed and required in its handler (table entry must be "none", item() and useCommand().invoke() require the input, command buttons take only commands without one; a missing-input error at run time for anything that gets around the types);
  - the menus' spread trigger named in the doc as inherited, waiting on T161. Merged origin/main (1a60fcd9; one conflict in components' index, one in the desktop's imports).
  - The launcher claimed Enter and the arrows and read Command from them; with the narrower claim it now names Mod+Enter, Mod+ArrowDown and Mod+ArrowUp. Workflow run with the macOS job started.
- 2026-12-19T00:27Z Run 50415614538 on the merged head 1a60fcd9 (with the macOS job) passed on arm64: unit-pictures, conformance, behaviour-1 and -2 (929 PASS, 0 FAIL, including launcher 17, app-grid 14, lock 13, notify 12, desktop menus, files.commands 3), macOS compile;
  - x86_64 behaviour and conformance passed, unit-pictures still running when read. Ready for review.
- 2026-12-19T00:51Z Merged origin/main again (46075454, no conflicts).
  - The combined launcher claims LAUNCHER_KEYS with text (its Command chords now named) and LAUNCHER_KEYS plus the grid keys while empty, reading no modifier there: no change needed.
  - Added launcher.mod-arrows-move-by-section, launcher.mod-return-reveals, combined.mod-arrows-move-by-section, combined.mod-return-reveals.
  - Run 50418366757: all passed but combined.mod-return-reveals, which pressed Command-Return on an app (an app always opens, by design); the check now reveals a file row (d26a5c84).
  - New run with the macOS job started.
- 2026-12-19T01:14Z Run 50421096705 on d26a5c84 (merged with origin/main at aeb97fca, macOS job included) passed whole, arm64 and x86_64: behaviour 976 PASS, 0 FAIL on arm64 (launcher 19, combined 21, app-grid 14, lock 13, notify 12, desktop menus 10, files.commands 3), unit-pictures, conformance, macOS compile.
  - Ready for review.
- 2026-12-19T01:48Z Merged origin/main at 392e8427 (renderer pin ecae9f02, T225 notifications on black, T223 scene kind) with no conflicts: head b2bea2d4.
  - The notification center claims plain Escape only and reads no modifier, so the narrower claim does not touch it.
  - Run 50424663746 (macOS job included) passed on arm64: behaviour 986 PASS, 0 FAIL (onblack 10, launcher 19, combined 21, app-grid 14, lock 13, notify 12, desktop 17, files 45), unit-pictures, conformance, macOS compile. x86_64: behaviour passed;
  - conformance had one first-frame failure on the lock screen compare entry (x86_64 does not decide the run); unit-pictures still running when read.
- 2026-12-19T01:53Z Landed on main as ea882f13 (branch run 50424663746 read: all arm64 jobs and the macOS compile green, behaviour 986 PASS; the x86_64 conformance job's one failure is a first-frame timing on a lock screen entry that came from main, and x86_64 does not decide a run; clean merge; merged tree type-checked, structure and style tests 10/10, the commands package's unit tests 25/25; the core and the packages name nothing of the renderer).
  - Mac module rebuilt and the workspace links refreshed by the build script (86 s); the owner's canvas and Tasks app reopened (healthy, 226 entries; recording rec-61).
  - Every entry rendered on the Mac before and after: 444 of 450 pictures identical;
  - what differs is the code examples' overview (the new page listed), the motion loops, and the desktop's 'a menu bar menu open' entry,
  - where File > Open is now shown disabled with nothing selected (the command has no handler that can run: correct, an unavailable item is shown disabled and never hidden).
  - The coordinator looked at the Commands page (the live note example with its menu bar, buttons and context area, the TSX beside the proposed Rust). The three choices are in the owner's inbox.
- 2026-12-19T01:53Z asked: The command system is on main and in your canvas: Code examples / Commands shows it live with the TSX and the proposed Rust side by side (kit/docs/commands.md has the whole design).
  - Commands are declared once (an id, a title, optionally a typed input); one shortcut table gives every command its keys per platform, and the type checker names a command with no entry;
  - handlers register in scopes that follow the React tree; the menu bar, context menus and command buttons are built from the same declarations.
  - The Files prototype runs on it. Three choices are yours; the options here are the recommended set and the main alternatives, and a note can change any one of them.
  - (1) What a developer writes: as built (shortcuts in one table apart from the declarations), or the shortcut beside each declaration.
  - (2) Two enabled handlers for one command at the same depth: throw in development, and in a release log it and show the command disabled (recommended), or log everywhere, or throw everywhere.
  - (3) Ids: lower-case dotted ('file.new-folder') as built, or with the app's id in front, or camelCase parts.
  - (1: As built, with the recommended handling of two handlers (throw in development, disabled in release), dotted ids;
  - 2: The same, but a command's shortcut written beside its declaration instead of in one table;
  - 3: The same, but ids carry the app's id in front (for a shared namespace in the shell);
  - 4: I will answer the three points in a note)
- 2026-12-21T02:07Z reworded: The command system is on main and in your canvas: Code examples / Commands shows it live with the TSX and the proposed Rust side by side (kit/docs/commands.md has the whole design).
  - Commands are declared once (an id, a title, optionally a typed input); one shortcut table gives every command its keys per platform, and the type checker names a command with no entry;
  - handlers register in scopes that follow the React tree; the menu bar, context menus and command buttons are built from the same declarations.
  - The Files prototype runs on it. Three choices are yours; the options here are the recommended set and the main alternatives, and a note can change any one of them.
  - (1) What a developer writes: as built (shortcuts in one table apart from the declarations), or the shortcut beside each declaration.
  - (2) Two enabled handlers for one command at the same depth: throw in development, and in a release log it and show the command disabled (recommended), or log everywhere, or throw everywhere.
  - (3) Ids: lower-case dotted ('file.new-folder') as built, or with the app's id in front, or camelCase parts.
  - (1: As built, with the recommended handling of two handlers (throw in development, disabled in release), dotted ids;
  - 2: The same, but a command's shortcut written beside its declaration instead of in one table;
  - 3: The same, but ids carry the app's id in front (for a shared namespace in the shell);
  - 4: I will answer the three points in a note)
- 2026-12-21T23:59Z Relayed by the Mac hardware's coordinator on 2026-12-21 as the owner's words while using our apps on an Apple Silicon laptop (a message between agents, not said to this coordinator directly):
  - "Also, on mac, we'll need to use mac-like shortcuts. Let the kit agent know that we should support both CMD-based shortcuts and CTRL-based shortcuts and that we can change mode based on what keyboard we detect, or what base machine we're running, or maybe a setting."
  - For the command system's design: a shortcut is declared once with a primary modifier, and which key that is (Command or Control) is one mode of the session, chosen from the machine, the keyboard or a setting. The system's own shortcuts in the compositor (move a window, leave full screen) follow the same mode. Not started: it is built with the command system, which waits on the three choices above.
- 2026-12-22T07:33Z answered: 1. Shortcuts separate from declarations: yes. 2. Yes let's throw in dev. Do we have a scope system to help with that? (Same multi panel each with possible focus that Studio has). 3. lower case dotted is fine, but let's use camelCase for the other parts file.newFolder.
- 2026-12-22T07:35Z The owner's answer, 2026-12-22, in their words: '1. Shortcuts separate from declarations: yes. 2. Yes let's throw in dev. Do we have a scope system to help with that? (Same multi panel each with possible focus that [the reference app] has). 3. lower case dotted is fine, but let's use camelCase for the other parts file.newFolder.'
  - Recorded as D220, with the spec's line (main 2b2d4515).
  - The answer to the owner's question: scopes exist and follow the component tree, and one can be disabled or modal. A scope that is in play only while its panel has the focus is not built: today an app enables it from focus by hand. It is built now, since throwing on two handlers is only right once two panels handling one command is not a conflict.
  - Work from here, with a new agent: ids to camelCase parts everywhere; the throw in development; focus-following scopes; then the remaining prototypes and the Tasks app moved onto the system.
- 2026-12-22T07:35Z assigned: commands agent
- 2026-12-22T07:36Z started
- 2026-12-22T07:42Z Commands agent started on the owner's answer, branch kit/t094-choices from origin/main (f85cb906).
  - Found: the framework tells a development build from a release by process.env.NODE_ENV ("production" in kit-react build and the snapshots; the reconciler and the style package read it). The throw uses that switch.
  - Found: the core already sends 'focus within this node' (the onFocusWithin prop, T203), so focus scopes need nothing in the core or the renderer.
  - Found: the several hundred hyphenated names in the Python checks are check names (files.commands-mod-up-in-sidebar), not command ids; three checks name ids. The top-level apps/ folder does not exist on main yet, so no app there names an id.
- 2026-12-22T07:42Z The focus scope's design, from the commands agent, read and accepted by the coordinator: a scope marked as a focus scope is in play for keys and the menu bar only while the focus is in it, or was last in it among its neighbors, as a native window with several panels behaves. Two panels that each handle Delete are then not a conflict; two handlers in one panel still are.
  - It needs nothing new in the core or the renderer.
  - The coordinator's conditions: the throw judges a settled state (a panel swapped in one update must not throw), roles are spelled like ids, and a window gives a panel the focus at start so that the menu bar is right from the first frame.
- 2026-12-22T08:00Z Ids, the throw and focus scopes are built and pushed (kit/t094-choices, 5dc30eed).
  - Unit: 38 commands tests pass on the branch; on main's src the new id, throw and focus tests fail (4 failures), and the type test fails on main's types (7 unused @ts-expect-error).
  - tsc 0, core tree test passes (autoFocus on any element).
  - Docs: commands.md (Ids, Focus scopes, Resolution, the owner's choices as D220), changes.md (two Act, two New/Note entries), review-checklist line 55 and a new 59.
  - Files: its sidebar and table are now two focus scopes; the table handles Select All.
  - Behaviour checks written: apps/canvas/test/commands.py (part commands, shard 3), focus-at-start list modes, Files and desktop Select All; first remote run started.
- 2026-12-22T08:40Z The two-panel check fails on the old registry and passes on the branch (remote, real keys and the menu bar).
  - With the merge base's registry, scope and window: all five commands.* checks fail; Delete is a conflict (hasConflict, not enabled), nothing runs, no focus in the document.
  - On the branch: commands.first-panel-at-start, delete-key-in-focused-panel, menu-select-all-in-focused-panel, menu-delete-in-focused-panel, back-to-first-panel and inactive-window-panel-current pass; focus-at-start.sway.list and list-scoped pass.
  - Workflow run 51008461858 (arm64) failed on two things of mine: canvas.switch (the Commands page with both examples took 7.6 frames, budget 6), so focus scopes got a canvas page of their own; and the desktop's new Select All check pressed a row out of view, fixed.
- 2026-12-22T09:22Z Workflow run 51014047360 on 88e8cfc0 (main merged in): arm64 all green; x86_64 green but conformance.
  - My parts pass on both: commands.* (6 checks), focus-at-start list and list-scoped (sway; ours on arm64), files.commands-select-all-follows-panel, desktop.bar.menu-select-all-in-table, the commands unit tests.
  - x86_64 conformance failed on canvas.switch: the Focus scopes page's second visit took 6.02 frames (budget 6; its first visit 3.22, the Commands page 2.99). Main's conformance is green on its last seven runs.
  - The page now keeps its lists' items out of view (as notesApp and settingRow do); a new run is started on the head with [x86_64].
- 2026-12-22T10:03Z Ready to land: kit/t094-choices at 44de90d8, run 51022116794 green on arm64 and x86_64, no FAIL line in any job.
  - Both: commands.* (6), files.commands-select-all-follows-panel, desktop.bar.menu-select-all-in-table, focus-at-start.sway.list and list-scoped, canvas.switch (the Focus scopes page 3.9 to 5.1 frames on x86_64), 38 commands unit tests.
  - arm64: focus-at-start.ours.list and list-scoped pass; x86_64 has no compositor (UNJUDGED by design).
  - Left of 'Done when' item 3: Messages, the desktop prototype's own menus and the Tasks app's other actions are not on the command system yet (not in this round).
  - Remote machine: nothing of mine left under the slots' build/.
- 2026-12-22T10:04Z The branch after the owner's three choices (D220) is reported ready (kit/t094-choices 44de90d8; run 51022116794 green on both architectures, as reported by the agent): ids in the new spelling with an error that names the right one, two enabled handlers at one depth throw in development, and panels as focus scopes, with Files moved onto them.
  - Not landed on that run: T440 and the fonts fix landed since the branch last took main, and a merge now conflicts in three files. It merges once, after the check-suite split (T436) is on main, and runs once more; that run is the landing run.
  - Not on the command system yet, noted and not holding this: Messages, the desktop prototype's own menus, and the Tasks app beyond its one command.
- 2026-12-22T10:04Z The coordinator holds the landing for one merge: T436 and T438 first (T436 turns behaviour.sh's parts into part files), then merge origin/main, commands as a part file, one real [x86_64] commit and its run.
  - Waiting for the coordinator's word that T436 and T438 are on main.
- 2026-12-22T10:15Z Merged kit/t436-parts (e82ee46e: main, T436, T438) at 971b7113; commands is a part file (440-commands.sh, shard 1).
  - Run 51031503346 on 23f13ca4 ([x86_64]) started, in parallel with T436's, as the coordinator asked.
- 2026-12-22T10:47Z Landing run 51031503346 on 23f13ca4 (over kit/t436-parts e82ee46e) green on arm64 and x86_64: no FAIL, no stopped.
  - My 10 lines pass on both; image-fonts 13 and back-to-back 6 PASS beside them; canvas.switch passes (worst 4.27 and 4.07 frames); 38 commands unit tests.
  - Shards: arm64 9m13s to 9m59s, x86_64 9m01s to 9m56s; the commands part took 4 to 5 s in shard 1.
  - Sent to the coordinator for landing.
- 2026-12-22T10:48Z checked: A design in spec 13: how a command is declared in TSX and in Rust, shortcuts per platform, enabled and ticked state, scopes (app, window, focused element), how menus and context menus are built from it, and how it reaches the shell's menu bar;
- 2026-12-22T10:48Z checked: Checked by the coordinator and on main.
- 2026-12-22T10:48Z done

## Result

The command system after the owner's three choices (D220) is on main as b24f9999.

Read by the coordinator in the landing run on both architectures and macOS's build (19 jobs green): the six two-panel checks (Delete from the keyboard and from the menu reach the panel that has the focus), Files' Select All following its panel, the desktop bar's Select All selecting all 34 rows, focus at start for a list, and nothing lost beside them.

Not done, and left unticked on purpose: of the third item, only Files is moved onto it. Messages, the desktop prototype's own menus and the Tasks app are T468.

Not verified: nobody has pressed Command-Delete on a Mac; only the macOS build ran. The owner can try it in the canvas's Focus scopes page once the canvas is rebuilt.

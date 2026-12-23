---
id: T170
title: Localization, stage 1: write localized (the package, the transform, the Tasks app)
status: done
owner: localization build agent (the checks agent)
area: kit
created: 2026-12-18
updated: 2026-12-22T13:15Z
parent: T165
---

## Goal

Stage 1 of the localization build plan (kit/docs/proposals/localization.md, section 9.2; D95): from the day it lands, every new text is written as <Tr> or t. Waits on the owner's four choices (T165).

## Choice

Localization, stage 1 is on main: text is written in English where it is shown, and the Tasks app and the app template are on it. Nothing looks different in English.

One question it raised: is an app's name translated?

- macOS translates the display names of its own apps (Notes is Notizen in German); third-party names stay as they are
- today the window titles 'Tasks' and 'Template' are written as messages, so they could be translated

1. An app's name is a message: our own apps' names can be translated, as macOS does
2. An app's name is fixed: the same in every language
3. Decide per app, later

## Answer

- 2026-12-22T13:14Z option 1: An app's name is a message: our own apps' names can be translated, as macOS does

## Done when

- [x] The package @rouge-kit/intl: Tr, t, t.string, Plural, Select, Ordinal, the message value's type, a first useLocale
- [x] The transform in the build plugin's pass: ids, the message, named values, the build errors (a value that is not a name, a shadowed t), proven on the list of cases taken from the existing library's own
- [x] The reconciler and our text props accept a message value; an English run time; a pseudo-language made from the English
- [x] The Tasks app converted: its strings table and its hand-made English plurals gone, its checks and pictures unchanged, and a pseudo-language run of its entries with every visible text bracketed
- [x] AGENTS.md and kit/docs/component-style.md say that new text is written localized; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-21T23:30Z assigned: localization build agent (the checks agent)
- 2026-12-21T23:30Z started
- 2026-12-21T23:30Z Unblocked by the owner's four choices (D217, 2026-12-21). Started; branch kit/t170-intl.
- 2026-12-21T23:33Z Picked up from the coordinator's brief.
  - Read: D217, the proposal's sections 3, 6 and 9, kit/docs/component-style.md, the style build pass (packages/style/src/transform.mjs, plugins.mjs), and the reconciler's text and label paths.
  - Worktree on kit/t170-intl, from main eeda391a.
  - Stage 1 of the coordinator's order is next: the package @rouge-kit/intl with unit tests, and the MF2 subset written as a list.
- 2026-12-21T23:41Z Step 1 done: the package @rouge-kit/intl (kit/packages/intl), commits 897a4bce and a8c9e988 on kit/t170-intl, [skip ci].
  - Exports: Tr, t, t.string, Plural, Select, Ordinal and their function forms (plural, select, ordinal); the message value (Msg, msg, isMsg, the Text type); useLocale; the pseudo-language (KIT_LANG=pseudo-long).
  - The MF2 subset: our own parser, canonical writer and formatter. The package's README lists what is supported and what is not; each unsupported feature is an error that names it.
  - A message value is text with String(), and a React child as an iterable: its text, or the text with the elements of its markup around their words. The reconciler will know it by a shared symbol, without importing the package.
  - Verified on the remote machine: 14 unit tests pass; tsc over kit is clean; npm's lock file regenerated there matches the one committed; lock-check passes.
  - Next: step 2, the transform in the build plugin's pass, with its table of cases written first.
- 2026-12-21T23:41Z checked: The package @rouge-kit/intl: Tr, t, t.string, Plural, Select, Ordinal, the message value's type, a first useLocale
- 2026-12-21T23:48Z Step 2 done: the transform (kit/packages/intl/src/transform.mjs), run in the style compiler's pass on its parse (packages/style/src/transform.mjs).
  - Its table of 31 cases was committed first (a777f4c9), before the transform (079c3f28).
  - The cases cover: text and React's JSX whitespace; values named by their expression; elements as markup named after their component (link, link2); Plural, Ordinal and Select lifted into one .match, several multiplied out; ids, contexts and notes; t, t.string and the function forms; an alias; and the build errors (a value that is not a name, two values of one name, a view in a sentence, a non-string context, a missing other, a shadowed t found by resolving the binding).
  - The id is base64url(sha256(message + U+001F + context)), first 8 characters, pinned by a check against node:crypto.
  - Remote machine: 45 intl tests pass (14 package, 31 transform); the style package's tests pass; tsc is clean; the regenerated lock file matches.
- 2026-12-21T23:48Z checked: The transform in the build plugin's pass: ids, the message, named values, the build errors (a value that is not a name, a shadowed t), proven on the list of cases taken from the existing library's own
- 2026-12-21T23:56Z Step 3 on kit/t170-intl (150326db, 03bf7266):
  - the reconciler takes a message value as text; host props aria-label and placeholder take one (HostText in @rouge-kit/react), and the library's text props the Tasks app uses are typed Text (string or message);
  - template rows (data the core draws) are made text with String() for now: formatting in the core is a later stage;
  - tsc clean on the remote machine.
  - Step 4, first pass: the Tasks app converted (tasksToolbar, taskList, details, choice, designRound, thread, threadComposer, previewButton, newTaskDialog, markdown, tasks-state, format.ts, the canvas file), and the canvas's thread panel; apps/tasks/src/strings.ts removed with its hand-made English plurals.
  - format.ts: every word and order is a message; month and day names stay messages until the core formats dates.
  - Remote: tsc clean, lock unchanged, the app's 45 unit tests pass (controllers render through the transform).
  - A pseudo check added to the app's behaviour checks (pseudo.every-text-bracketed); its first run is going on the remote machine.
- 2026-12-22T00:06Z Step 4 done on the remote machine (45c7cd4f):
  - the Tasks app's behaviour checks all pass, unchanged, and the new pseudo.every-text-bracketed passes (67 texts bracketed in the inbox, All Tasks, a file that cannot be read, an answered choice, a log, the New Task dialog);
  - the pseudo check proved itself on its first run: it found the reasons a task file cannot be read (parse.ts) and a preview's, still in English, now messages;
  - tsc clean; the app's 45 unit tests pass.
  - Left as they are, for stage 2 (the library): the library's own words in packages/components/src/strings.ts (the check allows exactly those), and a command's title (commands.ts, read by the library's titleOf).
  - Finding: the window's accessible name in the session is the renderer's default, not the app's; the check skips the window's root node.
  - Step 5: component-style.md has a Text section; the review checklist and app-structure.md say new text is written localized. AGENTS.md's line is proposed to the coordinator.
  - Workflow run started on 019fc9be with the x86_64 jobs (the lock file changed).
- 2026-12-22T00:06Z checked: The reconciler and our text props accept a message value; an English run time; a pseudo-language made from the English
- 2026-12-22T00:15Z Main merged into kit/t170-intl (a49d9311). The template app landed there tonight, and is now written localized (97932bdf), as the coordinator asked:
  - its strings.ts is gone; its words are t and Tr;
  - kit-react create turns t`Template` into the new app's name. A message's id is computed at build from its text, so no id is written in a file;
  - the List's label and emptyText props take Text;
  - making-an-app.md's table now says so.
  - Remote run: tsc is clean, create's 14 tests pass, and template.sh passes, with the template's check and the created Hello Notes app's check (10 PASS).
  - The workflow run on 97932bdf is in progress.
- 2026-12-22T00:44Z Workflow run 50932728747 on 97932bdf: every arm64 job passed, so the run is green.
  - unit-pictures passed, so the pictures are unchanged.
  - Behaviour shards 1-3 passed, with the Tasks app's checks and the pseudo check.
  - Conformance passed, and so did the compositor build.
  - On x86_64, build and behaviour-3 had passed when this was written; the other x86_64 jobs were still running.
  - Stage 1 is ready for the coordinator to read and land.
- 2026-12-22T00:44Z checked: The Tasks app converted: its strings table and its hand-made English plurals gone, its checks and pictures unchanged, and a pseudo-language run of its entries with every visible text bracketed
- 2026-12-22T00:46Z Stage 1 landed on main as 53e531bf (from kit/t170-intl at 97932bdf; kit run 50932728747 green on arm64 and x86_64, pictures unchanged, the pseudo-language check passing). The coordinator read the package's interface and README, the reconciler and style-transform changes, and the run.
- 2026-12-22T00:46Z Run 50932728747 passed on x86_64 as well: every job is green on both architectures.
- 2026-12-22T00:48Z asked: Localization, stage 1 is on main: text is written in English where it is shown, and the Tasks app and the app template are on it. Nothing looks different in English. One question it raised: is an app's name translated? - macOS translates the display names of its own apps (Notes is Notizen in German); third-party names stay as they are - today the window titles 'Tasks' and 'Template' are written as messages, so they could be translated (1: An app's name is a message: our own apps' names can be translated, as macOS does; 2: An app's name is fixed: the same in every language; 3: Decide per app, later)
- 2026-12-22T00:49Z Stage 2 started (kit/t170-stage2 from main 335ce7d2), after the coordinator's word:
  - the library's own words (packages/components/src/strings.ts) and the command titles;
  - the pseudo check no longer excuses the library's words.
  - Open question 14 (unwrapped text) has gone to the coordinator, since this stage needs it.
- 2026-12-22T01:05Z Stage 2 on kit/t170-stage2. The library's own words are messages:
  - packages/components/src/strings.ts and its export are gone; each default is a t at its use (closeLabel = t`Close`, t`Expand ${name}`, t`${title} Width`);
  - every text prop in the library is typed Text, and template rows are made text with String();
  - the Sidebar's unused strings override prop is removed (nothing passed it);
  - commands: command and menu titles take Text, the standard commands' titles and the key words (KEY_WORDS, context key) are messages, and the commands document sent to the core holds them written as text;
  - a menu's value and test id come from its title's English (new: sourceOf in @rouge-kit/intl), so they are the same in every language;
  - the Tasks app's Send Answer title is a message.
  - Unwrapped text (question 14, built as recommended, pending the owner's word): the build reports text outside a message, as an error in the component library and a warning in an app, nothing in a canvas entry or a test. The level is decided in one place (unwrappedLevel). The library's unit test now runs that check on every source.
  - The Tasks pseudo check no longer excuses the library's words, and passes (69 texts bracketed).
  - New behaviour part pseudo-entries (shard 3): every canvas entry of the library and the Tasks app in the pseudo-language, with no library word left in English where the library writes it.
  - 15 s of snapshots.
  - Proven by a revert: with the Close, Zoom and No Items defaults put back in English, it failed with 34 findings.
  - Remote: tsc clean; unit tests of intl (49), commands (25), components (62), style, cli and tasks pass.
- 2026-12-22T01:09Z Stage 2 is complete on kit/t170-stage2 at 383d42dd.
  - On the remote machine, pseudo-entries passes as it is (library: 88 entries, Tasks: 16).
  - It was proven twice by a revert: with the Close, Zoom and No Items defaults back in English, it failed; and with the key words back in English, it failed again.
  - A scan of the whole tree found no unwrapped text in the library, the Tasks app or the template. It warns in apps/canvas (17 warnings, its own interface: question 16 is open), apps/demo (40), the prototypes (26), dev-strip (2) and web-demo (3).
  - Workflow run started with the x86_64 jobs: the npm lock changed, since commands now depends on intl.
  - Waiting on runners: the organization's limit was reached tonight.
- 2026-12-22T01:32Z Stage 2: workflow run 50941861758 on 383d42dd passed every job, on arm64 and x86_64.
  - Pictures are unchanged in English, and pseudo-entries ran in shard 3.
  - macOS was not asked for: no Rust changed.
  - kit/package-lock.json changed: @rouge-kit/commands now depends on @rouge-kit/intl.
  - Ready for the coordinator to read and land.
- 2026-12-22T01:32Z Stage 2 is ready on kit/t170-stage2 (383d42dd; kit run 50941861758 green on both architectures, pictures unchanged): the library's own words and the command titles are messages. Held by the coordinator until the scroll fix and the renderer update are on main, so that their runs are not on a stale tree a third time; it then merges main and lands on a run at the new renderer. Its lock file changes, so the owner's canvas and Tasks app are reopened at that landing.
- 2026-12-22T01:33Z Stage 2 is held by the coordinator until the scroll fix and the renderer update are on main.
  - Once they land: merge origin/main into kit/t170-stage2, push once, and the coordinator lands on that run.
  - Stage 3 is not started.
- 2026-12-22T01:33Z What stage 3 (formatting in the core: numbers, dates, lists, plural rules for every language) needs, from the agent's report, kept here for when it starts:
  - it starts after the renderer update lands, because the Unicode crates it adds must match the versions the renderer pins, and the update moves them
  - new crates in the image's vendored set (ICU4X's plurals, decimal, date and time, list; relative time is not yet stable upstream), licence Unicode-3.0, already in the tree
  - one decision with the base system's coordinator: formatting data compiled into each program (about 1.3 MB for all languages) or one shared file in the image; it can start compiled-in
  - the owner's questions it waits on: build time against run time for catalogs (the proposal's question 8), and the file format before the stage ends (question 6)
  - The unwrapped-text check is built at the proposal's recommended level (an error in the library, a warning in apps); that level is the owner's question 14, not yet asked.
- 2026-12-22T03:14Z Stage 2: merged main (the renderer update) into kit/t170-stage2 at 58579491.
  - Shard conflict resolved: pseudo-entries kept in shard 3, beside main's new parts.
  - Remote: tsc clean, pseudo-entries passes, the Tasks behaviour passes.
  - The landing run is started with the x86_64 jobs.
- 2026-12-22T03:37Z Stage 2 landing run 50961284351 on 58579491 (main with the renderer update merged) passed every job on arm64 and x86_64.
  - Ready for the coordinator to land.
- 2026-12-22T03:39Z Stage 2 is on main (a18bebed), landed by the coordinator on run 50961284351, read green on every job of both architectures. The owner's canvas and Tasks app were stopped, the checkout leveled and both reopened: 291 entries load, no missing module.
  - Seen in the canvas's log after reopening: the new check warns three times about locals named t in the Tasks app's preview.ts. A small follow-up, given to the localization agent with the entry for kit/docs/changes.md.
- 2026-12-22T03:47Z Follow-up to stage 2, on kit/t170-stage2-warnings at ffc13e73.
  - The translation pass run over every app and package printed 7 warnings of a local named t in a file that imports t:
  - apps/tasks/src/preview.ts, three: the ones the canvas printed at each start;
  - apps/tasks/src/parse.ts;
  - packages/commands/src/notation.ts, packages/components/src/table.tsx and textInput.tsx: these three were mine, from stage 2.
  - All 7 locals are renamed. A new unit test, packages/intl/test/workspace.test.mjs, runs the pass over the workspace and fails on any diagnostic.
  - Proven by a revert: with the old textInput.tsx and preview.ts it fails with exactly those four warnings.
  - Text outside a message is still a warning in 88 places, none in the library or the Tasks app. They are in apps/canvas (question 16), apps/demo, the prototypes (ruled out), dev-strip and web-demo; left as they are.
  - kit/docs/changes.md has the Act entry for stage 2.
  - Remote: tsc clean; unit tests pass (intl 50, commands 25, components 62, tasks 45). The workflow run is started.
- 2026-12-22T04:08Z The warnings follow-up: run 50966142585 on kit/t170-stage2-warnings at ffc13e73 passed every job on arm64 and x86_64.
  - Ready for the coordinator to land.
- 2026-12-22T04:09Z Follow-up on main: the seven locals named t beside an imported t are renamed (three of them printed a warning at each start of the Tasks app and the canvas), a workspace check fails on any such diagnostic, and kit/docs/changes.md has stage 2's entry for app authors. Landed on run 50966142585, read green on every job on both architectures. The apps coordinator is told. Stage 3 waits for the owner.
- 2026-12-22T04:42Z Main's run on the warnings follow-up (50969466874, f9c2630b) was red on one check, animated-number.burst.never-blank, which this change does not touch; it also failed on another branch's x86_64 the same hour. Followed in T433.
- 2026-12-22T13:14Z answered: option 1 (An app's name is a message: our own apps' names can be translated, as macOS does)
- 2026-12-22T13:15Z checked: AGENTS.md and kit/docs/component-style.md say that new text is written localized; the workflow run read by the coordinator; landed on main
- 2026-12-22T13:15Z done

## Result

Localization's first stage is on main: text is written in English where it is shown, and the Tasks app and the app template are on it. Nothing looks different in English.

It raised one question, and the owner answered it, 2026-12-22: "An app's name is a message: our own apps' names can be translated, as macOS does."

That is what the code already did (the window titles 'Tasks' and 'Template' are messages). It is now a rule in kit/docs/component-style.md, under Text, and a refinement in D217's record.

The working rules and the component rules say new text is written localized; the landing runs were read by the coordinator when each part landed.

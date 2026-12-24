---
id: T171
title: Localization, stage 3: the kit-intl crate (messages, plurals, formats)
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-18
updated: 2026-12-24T02:26Z
blocked: Step 2 is finished and waits for the coordinator to land it: kit/t171-formats at abc57a66c, its whole run green (51456338126). Tried again now, nothing pushed: it merges with today's main without a conflict, and with the seventh tree (kit/joint-g0, b0a37d6cf) with one, in the dated list of kit/docs/changes.md, where both entries stay. Step 3 waits for the first program in the image that reads the file.
parent: T165
---

## Goal

Stage 3 of the localization build plan (kit/docs/proposals/localization.md, section 9.2; D95): the crate that parses and formats messages, with no dependency on the renderer, so that the base system's services can use it too.

Nothing blocks it: the owner chose the message syntax on 2026-12-21, MessageFormat 2 (D217).

Three later stages of the plan (4, 5 and 7) and the base system's part (T172) build on it, and localization is wanted in the first release (D95).

## Done when

- [ ] A crate kit-intl with no dependency on the renderer or the core's drawing:
  - MessageFormat 2 parse and format,
  - CLDR plural rules,
  - the formats on ICU4X (dates, times, numbers, lists, relative time, bytes, duration),
  - the catalog reader and its compact form,
  - the serialized message that crosses a process boundary
- [ ] Proven by unit tests, the standard's conformance tests that apply, and formats checked against ICU4X's own output;
  - the formatting data's size measured, compiled in and as one shared file, for the OS coordinator
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:36Z Requirements added by the OS coordinator, now section 9.4 of the proposal: values are inert (plain text, bidi isolates, with a test);
  - a missing domain shows a generic line and is logged, English never crosses the boundary; English with no catalog on disk;
  - the formatting data as one shared file or compiled in, to settle with the OS coordinator.
- 2026-12-23T19:12Z assigned: t194-overlays
- 2026-12-23T19:13Z started
- 2026-12-23T19:27Z The plan is with the coordinator; no code yet.
  - The data can come from ICU4X's published crates as ordinary pinned inputs, nothing copied into the tree.
  - Measured on arm64 over an empty program: messages, plurals and numbers for every language 131 KB; every format compiled in 2.03 MB; every format read from one shared file 262 KB a program and a file of 1.01 MB (201 KB for sixteen languages). x86_64 is not measured.
  - Step 1 is messages, plurals, numbers, catalogs and the serialized message: what T172 can use.
  - Waiting for the coordinator on four questions: one way for the formats' data, when a value is isolated, MF2's conformance files, one crate that is Apache-2.0 only.
- 2026-12-23T19:35Z reworded the goal; it was:
  - Stage 3 of the localization build plan (kit/docs/proposals/localization.md, section 9.2; D95): the crate that parses and formats messages, with no dependency on the renderer, so that the base system's services can use it too.
  - It can be built beside stage 1. Waits on the owner's choice of the message syntax (T165).
- 2026-12-23T19:36Z The coordinator approved the plan and step 1 is started, on the branch kit/t171-messages from main.
  - Settled: the formats' data has one form, the file; values are isolated only where right-to-left text is involved, and direction overrides are always taken out; our own cases run everywhere, Unicode's conformance files only by a command run by hand; the crate's page names the functions that rest on icu_experimental.
  - Asked: whether the plural rules and the number symbols, which step 1 needs, are compiled in or in the file too. The parser, ids, the serialized message and the catalogs come first and do not depend on it.
- 2026-12-23T19:53Z Step 1 is written and pushed on kit/t171-messages: the crate kit/crates/intl.
  - On a hosted arm64 runner: its 19 tests pass, and thirteen faults put in on purpose are each seen by one.
  - One file of cases (messages, ids, errors, texts in nine languages) is run by the Rust and by the TypeScript, and both give the same. The TypeScript side takes the same rule for values: direction controls out, isolates only where right-to-left text is involved.
  - Unicode's own cases, run by hand at the release LDML48.2: all 133 messages that are not MF2 are refused; of those we read, 18 differ, in three kinds that the crate's page names.
  - A program that sends messages is 197 KB larger with it, one that shows them 262 KB.
  - Left before it can land: a picture of right-to-left names with the isolates, and a whole kit run with macOS and x86_64.
- 2026-12-23T20:02Z The full run 51425098509 of step 1 is going, and the coordinator reads the code meanwhile.
  - On their word a function's option that nothing follows (minimumFractionDigits) is now an error that names it, on both sides; it was read and ignored. It waits here for the run's end before it is pushed and checked.
- 2026-12-23T20:15Z Step 1's run is still going; two small changes wait for its end: an option nothing follows is refused, and a message that cannot be shown is told once, a hundred at most.
  - Step 2 (dates, times, relative times, lists, durations, percents, currencies, sizes of files) is written on its own branch on top, kit/t171-formats, and is at its first compile on a hosted runner.
  - The formats' data is one file, made by a small program (kit/crates/intl/data) from ICU4X's published crates; it is mapped, or carried by a program.
  - With no file every format has a plain form (2026-12-18 14:05), for a journal.
  - Unicode's texts for fourteen languages are not put in the repository: a command run by hand compares against the platform's Intl, and the checks hold a short list.
- 2026-12-23T20:31Z Step 1's whole run (51425098509, c116f55b3) is read by the coordinator: 0 FAIL on arm64 and macOS. It is in the fifth tree.
- 2026-12-23T20:49Z Step 2 is written and checked, on kit/t171-formats at 31d213eff, on top of step 1.
  - Nine formats: dates, times, both together, relative times, lists, durations, percents, currencies, sizes of files.
  - On hosted runners of both architectures all 29 tests pass; seventeen faults put in on purpose are each seen by a test.
  - 327 values in fourteen languages against the platform's Intl: 310 the same. The others are named in the crate's page; one kind is a fault of ICU4X (the percent sign in Arabic and Persian digits).
  - A program that only sends or shows messages is as small as in step 1 (197 and 262 KB on arm64, 214 and 295 KB on x86_64); one that writes dates and lists is 459 KB, 479 KB on x86_64.
  - The data file is 927 KB for every language, 180 KB for sixteen. A format takes 1 to 6 microseconds, so nothing is cached.
  - Left: a whole kit run of it, after step 1 is on main.
- 2026-12-23T20:55Z Step 1 is ready to land: kit/t171-messages at f8a0f82c6.
  - The whole kit run 51425098509 passed on c116f55b3: arm64, x86_64, the compositor and macOS.
  - Since then four small commits, checked on a hosted runner: a message that cannot be shown is told once and a hundred at most, an option nothing follows is refused, an unreadable catalog is named by its domain cut short, and the page's figures. 20 tests of the crate and 53 of the package pass, and the three faults put in on purpose are seen.
- 2026-12-23T21:11Z The coordinator's word: step 1's last commits go in the next merge to main; step 2's full run comes after that, once main is merged into kit/t171-formats (now 4586834f2).
  - The 31 crates new in the lock all pass the licence rule of the system helper's check: 19 in the crate's own build, 12 only in the program that makes the data file.
  - A program that only sends messages carries no formatter, but its build compiles 74 crates instead of 47, 10 s more on four processors.
  - The data file is the same bytes on both architectures, in debug and release builds, and in any order of the languages.
  - The OS coordinator is asked for the file's path in the image, its languages and who writes the element.
  - ICU4X's percent sign with Arabic and Persian digits is on the list of what could be reported (os/docs/upstream.md); nothing is reported.
- 2026-12-23T22:44Z Step 1 is on main in 3fd9f4b67 and b7b7187ca: messages and plurals. Step 2, formats, is ready on its branch and goes in with the next tree.
- 2026-12-23T22:46Z Step 1 is on main (the fifth tree, b93445ce6). Main is merged into kit/t171-formats, now abc57a66c, with no conflict: the branch changes only step 2's files.
  - Its full run is started: 51456338126, with macOS and x86_64. About an hour, since x86_64 starts after arm64.
  - Nothing is pushed to the branch until it has ended.
- 2026-12-23T23:31Z Step 3's questions are answered by the OS coordinator (their message of 23:31Z).
  - The file is /usr/share/kit/formats, and a service's messages are /usr/share/kit/messages/<service>/<language>.json.
  - All of the library's languages go in, 927 KB, with no list of ours: the image already has every language the C library knows.
  - I write the element, on a branch, as part of the desktop's elements, at the same commit as the programs that read it. It is built once for both architectures. The OS coordinator reviews it.
  - It lands with the first program in the image that reads the file, not before.
- 2026-12-23T23:51Z Step 2's whole run is green: 51456338126 on kit/t171-formats at abc57a66c. arm64, x86_64, the compositor and macOS.
  - No FAIL line in its logs. The crate's 29 tests passed on both architectures; its two by-hand ones are left out there, as meant.
  - Not judged, and none of it is about this crate: on arm64 four launch checks that the hosted machine does not allow; on x86_64 the checks that need our compositor, which is built on arm64 only.
  - The branch merges with today's main without a conflict (tried, not pushed). It waits for the coordinator to read the run and land it.
- 2026-12-24T01:31Z blocked: Step 2 is finished and waits for the coordinator to land it: kit/t171-formats at abc57a66c, its whole run green (51456338126). Tried again now, nothing pushed: it merges with today's main without a conflict, and with the seventh tree (kit/joint-g0, b0a37d6cf) with one, in the dated list of kit/docs/changes.md, where both entries stay. Step 3 waits for the first program in the image that reads the file.
- 2026-12-24T01:31Z Correction on the one conflict with the seventh tree, in kit/docs/changes.md: this branch has nothing of its own in that place. The tree's entries stay as they are, and the conflict is solved by taking them.
- 2026-12-24T02:26Z Step 2 is on main in 3c2b686fe: dates, times, lists, lengths of time, percents, currencies and sizes in the person's language; its own run was green on both architectures. Left: the data's element in the image, with the first program that reads it.

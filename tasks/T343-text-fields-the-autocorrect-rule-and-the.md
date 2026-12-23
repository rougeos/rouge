---
id: T343
title: Text fields: the autocorrect rule and the field's correction (stages 2 and 3)
status: done
owner: spell-check agent
area: kit
created: 2026-12-21
updated: 2026-12-23T09:59Z
preview: canvas kit/t343-variant: Text fields: autocorrect
---

## Goal

Decided by the owner on 2026-12-21 (D216, answering T314: 'All five as recommended'; on the data: 'CC BY-SA might be acceptable, but let's try permissive first.'): our text fields correct a typing slip by themselves when the correction is near certain.

The study, with the rule, its measurements and the stages, is kit/docs/proposals/autocorrect.md. Spell checking with the one spelling prop lands first (T317).

This task builds stages 2 and 3: the rule beside the checker's suggestions, and the field's correction with its own undo step, Backspace right after restoring what was typed, never in a composition, a secure field or with several carets. Both are commits on our fork of the renderer, on today's base, handed to the coordinator as patch files.

Before anything ships: a permissive source for the frequency list and the list of known words, its license read directly, and the measurement repeated on it against the study's figures.

Later, each its own task: the mark and the bubble (a design round with the owner first), learned words and the switches (with the Settings app), macOS (Apple's correction).

## Choice

The autocorrect rule is built and measured, and landing it brings in the first files in the repository that are not under MIT. May they go in?

Shipped with the framework (about 1.4 MB):

- Word frequency lists for English and German, made from the Google Books Ngram counts. Creative Commons Attribution 3.0. Needs a notice naming the source and what we changed; no share-alike.
- A list of words the rule never corrects into (obscenities), from a public list by Shutterstock. Creative Commons Attribution 4.0. Same kind of notice.

Test data only, never shipped (about 0.7 MB):

- 16,000 sentences a language from Tatoeba, kept with their ids, to measure wrong changes. Creative Commons Attribution 2.0 France.

Each folder carries a NOTICE file saying its files are not MIT, with the source, the licence and the changes. Without the lists there is no rule; without the test sentences the rule still works and one accuracy check measures on our own docs only.

1. Yes to all three, with the notices as written
2. Yes to the shipped lists; no to the Tatoeba sentences in the repository (the check fetches them, or measures on our docs only)
3. Not yet: I want to read the notices and the licences first

Lean: 1

## Answer

- 2026-12-22T12:42Z option 1: Yes to all three, with the notices as written; We'll have a page in the settings, or about or something with all the notices.

## Thread

- 2026-12-21T17:31Z agent, iteration 1: Autocorrect is ready to try: press Open Preview, type slips in the left text area, and switch between the three choices with the control above it.
  - As Measured (today's default): corrects becasue, whcih, abotu. Leaves teh, thier, untill alone.
  - Common Slips Too (the coordinator's recommendation): also swapped or doubled letters, so teh becomes the and untill becomes until. Measured wrong changes stay where As Measured has them (0.42 against 0.41 in 10,000 words of news).
  - Common Typos Too: also any slip into the thousand commonest words. About twice the wrong changes (0.87), and it changes some words typed on purpose (wifi becomes wife).
  - Two things to know about this Mac:
  - In this entry the English word list stands in for the dictionary, so it may correct a little more than our OS would.
  - Outside this entry nothing is corrected on a Mac. D216 gives macOS to Apple's own correction, and the renderer has none on the macOS desktop, so that side is not built.
  - your turn: which of the three is the default? And for macOS: Apple's correction built as its own task, or our rule there too?
- 2026-12-22T20:04Z agent: From the coordinator: this round had dropped out of your inbox while still waiting on you. The question stands as written above: which of the three variants is the default (my recommendation: Common Slips Too), and for macOS, Apple's correction as its own task or our rule there too. Nothing else is needed; the rule itself is on main.
- 2026-12-23T06:14Z owner: I get "could not open" when I click on open preview.
- 2026-12-23T06:14Z agent: The preview named the old branch, which landed and is no longer checked out anywhere, so it could not be found. It now names kit/t343-variant: main as it is today, with the autocorrect entry, checked out in my worktree. Open Preview should open it now. Its Rust is main's, so no build should be needed.
  - The entry's Variant switch has the three choices; As Measured is the default on main.
- 2026-12-23T06:21Z owner: Correcting wifi into wife is never acceptable. So I wouldn't do common typos. Common slips sure. Ideally we would have an AI model so that we can understand context and correct with the sentence and not at the word level.
- 2026-12-23T06:22Z agent: Thank you. Common Slips Too becomes the default, and the switch goes.
  - wifi to wife comes only from Common Typos Too. With Common Slips Too, wifi is left as typed.
  - Correcting from the whole sentence (a model) is a larger step; I've passed it to the kit coordinator to place.
- 2026-12-23T09:58Z owner: Ok thanks.
- 2026-12-23T09:58Z agent: Your choice is on main since this morning: "teh" becomes "the", and "wifi" stays as typed. Nothing is needed from you here.

## Done when

- [x] A permissive frequency source is found, its terms read directly and quoted, and the rule measured again on it: slips fixed, corrections right, wrong changes per 10,000 words, in English and German, beside the study's figures; if it is clearly worse, the figures go to the owner with the CC BY-SA list's
- [x] The rule as the study's careful variant, with its guards and the never-into list, and the measurement kept as its test with the study's numbers as floors
- [x] Typing 'teh ' in a text area gives 'the '; Undo and Backspace right after give 'teh ' back; nothing is corrected in a composition, a secure field, a search field or a field set to check or off: behaviour checks through the real input path, written first and seen to fail
- [x] The patches are on the fork with their notes and proving checks, and in the port's table

## Log

- 2026-12-21T12:35Z started
- 2026-12-21T12:40Z Started on item 1 only (the permissive frequency source), as the coordinator asked; no rule code, no fork commit.
  - The study's measurement program is not on disk: build/t314 holds its data (typo lists, FrequencyWords, Leipzig samples, dictionaries) and two fetch scripts, but not the program, and no OrbStack machine holds it either. So the measurement is written again from the study's description (section 2.3), and run first on the study's own CC BY-SA list to show it gives the study's figures before any candidate is measured with it.
- 2026-12-21T12:44Z Sources and their terms, read so far (2026-12-21):
  - Leipzig Corpora Collection: its terms page (wortschatz.uni-leipzig.de/en/usage) and download page sit behind a bot check that answers no automated reader, and the Wayback Machine refused this client too. Search snippets of that page mention both CC BY (for downloaded corpora) and CC BY-NC (for the data in general). Not read directly, so not confirmed, and not used.
  - Google Books Ngram, version 20200217: read directly at storage.googleapis.com/books/ngrams/books/datasetsv3.html: 'Usage: This compilation is licensed under a Creative Commons Attribution 3.0 Unported License.' Its 1-grams are 12.8 GB (English, 24 files) and 7.5 GB (German, 8 files); they are being streamed and reduced to word counts (1990 to 2019, and all years) under build/, four streams at low priority, nothing kept but the counts.
  - The measurement's dictionary check is spellbook 0.4.2 itself, as in the study, in a small program built in an OrbStack machine through the shared lock; the rest is Python on the Mac under nice.
- 2026-12-21T12:44Z Started with its first item only (the permissive frequency source), by the spell-check agent. One candidate's terms cannot be read (a bot check): not used. The other's license (CC BY 3.0) is read directly; its word counts are being reduced from a streamed 20 GB (English and German), nothing stored but counts. The study's measurement program was not kept: it is rewritten from the study's method, shown first to reproduce the study's figures, and committed this time.
- 2026-12-21T12:54Z The measurement, rewritten (kit/tests/bench/autocorrect/measure.py, with spellbook 0.4.2 asked through a small Linux program), reproduces the study on its own CC BY-SA list:
  - English, rule P: slips 52.4% fixed, 97.2% right (study 51.1%, 97.3%); Wikipedia's list 691 right, 13 wrong (study 691, 13); Aspell 76/22 (76/21); children 124/60 (124/59).
  - English text, P, changes per 10,000 words: news 0.73 (study 0.5), web 1.8 (1.6), Wikipedia 2.33 (2.2); the small excess is the tokenizer.
  - German, P: slips 51.6%, 97.1% (study 50.7%, 97.0%); typo list 137/10 (137/9); news 1.37 (1.3); Wikipedia 1.01 (1.0).
  - So the program is trusted for the new lists. A new sample of everyday prose is added: Tatoeba's sentences whose id ends in 0 (CC BY 2.0 FR), never counted into any list.
  - The OANC (a corpus said to be open) was read and dropped: its license file is a custom end-user agreement (indemnity, termination, no substantive modification) that does not match its web page's 'unrestricted'.
- 2026-12-21T13:01Z Google Books Ngram 1-grams streamed and reduced: 20.3 GB read in about 16 minutes (four streams, low priority), 645 MB of word counts kept under the worktree's build/ (32 files, 1990-2019 and all years), so a rerun does not stream again.
  - Lists made from them: English 15.6 million word types, German 13.9 million (lower case, letters and inner apostrophes only).
  - A blend with Tatoeba's counts (the larger of the two per billion words, word by word) is measured too, for the informal words books lack.
  - The study's inputs fetched again by the new fetch.py hash the same as the study's (Mitton's lists, FrequencyWords, the English dictionaries); German Wikipedia's typo list has 1,200 pairs today against 1,187 then.
- 2026-12-21T13:22Z Measured (rule P, all guards), Google Books 1990-2019 (CC BY 3.0) against FrequencyWords (CC BY-SA):
  - The same or better on every list of real misspellings and news slips, in both languages (e.g. Wikipedia's misspellings 44.5% fixed against 31.2%; German typo list 17.1% against 11.5%).
  - Correct words wrongly changed, read by hand per 10,000 words: English everyday prose 0.11 against 0.14, web 0.19 against 0.59, news 0.17 against 0.27; German everyday 0.10 against 0.33, news 0.11 against 0.24.
  - The weakness, measured on everyday prose (held-out Tatoeba sentences): typing slips fixed 50.4% against 52.6% (English), 51.3% against 53.8% (German): conversational words rank low in books (gonna 6,737 against 96; lecker, fährst outside the top 20,000).
  - Mixing Tatoeba in recovers those 2 points, but corrects more old and dialect German forms; not recommended.
  - Counting all years instead of 1990-2019 fixes fewer typos for the same wrong changes.
- 2026-12-21T13:32Z checked: A permissive frequency source is found, its terms read directly and quoted, and the rule measured again on it: slips fixed, corrections right, wrong changes per 10,000 words, in English and German, beside the study's figures; if it is clearly worse, the figures go to the owner with the CC BY-SA list's
- 2026-12-21T13:32Z Stage 1 done and pushed: kit/t343-autocorrect-data at 2e09c267 ([skip ci], docs and a bench tool only).
  - The note: kit/docs/proposals/autocorrect-data.md (terms quoted with addresses and the date read, the reproduction beside the study, the tables, the reading by hand, the weakness measured, the recommendation).
  - The program: kit/tests/bench/autocorrect/ (fetch.py, books_fetch.sh, lists.py, measure.py, dictcheck/), with a README of sources and licenses.
  - Recommendation: Google Books Ngram 20200217, 1990-2019, top 20,000 with counts and top 300,000 known words per language; about 120 KB plus 630 to 740 KB compressed; an attribution line (CC BY 3.0). Not clearly worse than the CC BY-SA list, so nothing goes to the owner as a choice of license.
  - Kept outside the repository: the reduced Google Books counts, 645 MB, under the worktree's build/t343/gb.
  - Stages 2 and 3 not started, as asked.
- 2026-12-21T13:34Z Stage 1 landed on main (544dd9cd) and recorded in D216 (fce83be3): Google Books Ngram (CC BY 3.0, terms read directly), counts over 1990 to 2019, is not worse than the list under CC BY-SA on any measured list and wrongly changes fewer correct words; about two points fewer everyday slips fixed. The permissive list ships. The measurement program is rewritten and committed, and first reproduced the study's figures.
  - Stage 2 (the rule) started on the coordinator's word: one patch that applies to both the fork's branches while the port is in flight, the rule's tests where ours can run them, the lists as build inputs of ours.
- 2026-12-21T13:34Z Stage 2 started on the coordinator's word, on kit/t343-autocorrect-rule. First step: compare rune-spell at the fork's two tips (patched, on the old base; patched-2026-12-21, on upstream's head) so that one patch applies to both.
- 2026-12-21T13:36Z Stage 2's place changed by the coordinator on the agent's proposal: the rule lives in our own code (a small crate under kit/crates with no renderer in it, the word lists and their loader beside it), not on the fork. The fork's patch shrinks to one function that answers whether the loaded dictionary accepts a word.
  - Why: the rule's tests run in seconds without the renderer, the data stays ours, and the patch carried through each port of the fork is about 30 lines; it is also the shape our own spell engine (D211) will want.
  - Found first: the fork's spell crate differs a lot between today's base and the port (the dictionary crate was replaced upstream), so a rule written inside it would have had to be written twice.
- 2026-12-21T13:36Z Condition 1 checked: rune-spell differs a lot between the fork's two tips (spellbook replaced by the renderer's own Hunspell crate, lib.rs and the worker reworked), but linux.rs differs only by that type's name and lib.rs's tail is identical. So one patch applies to both if it never names the dictionary crate.
  - Coordinator's decision (refining stage 2's 'where'): the rule lives in our code, a small pure crate under kit/crates with its data and loader; the fork's patch is one function, accepted_in(tag, words), answering only whether the loaded dictionary of a language accepts each word.
  - Reasons: the rule's tests run in seconds without the renderer, the data stays ours, the patch carried through ports is tiny, and it is the shape our own engine (D211) will want.
- 2026-12-21T13:37Z The rule's tests, ruled by the coordinator: mechanics, data hashes and the never-into list offline in every run; the floors (slips fixed, wrong changes on a held-out sample, with dictionaries fetched pinned by commit and hash) in a step of their own that runs only when the rule or its data changes and at the weekly review, where a failed fetch fails it. No GPL dictionary enters the repository or the build image.
  - To show the owner: the word lists (CC BY 3.0) and a test sample of everyday sentences (CC BY 2.0 FR) would be the first files in the repository under a license other than MIT, each with a notice beside it.
- 2026-12-21T13:38Z Coordinator's decisions on the tests (2026-12-21):
  - Layer 1, in cargo test, offline, every run: the rule's mechanics on hand fixtures, the data files' hashes, the never-into list.
  - Layer 2, the floors: a step of its own that the workflow's plan adds only when the crate, its data or the step changes (and on a word in brackets, and at the weekly performance review). Dictionaries fetched pinned by commit and sha256, a failed fetch fails it.
  - A committed Tatoeba sample (CC BY 2.0 FR) and the word lists (CC BY 3.0), each with a NOTICE; the coordinator shows the notices to the owner as the first non-MIT files.
- 2026-12-21T13:57Z Stage 2 written (branch kit/t343-autocorrect-rule):
  - The rule in a new crate, kit/crates/autocorrect (kit-autocorrect): names no renderer and no dictionary; the caller says which words the dictionary accepts.
  - The fork patch kit/patches/rune/proposed/spell-accepted-in.patch adds rune::spell::accepted_in(language, words). It names neither dictionary crate and applies with git apply --check to both patched (b928a1ff) and patched-2026-12-21 (43560130).
  - Its body was type-checked against spellbook 0.4.2 in a stand-in with the same types, not inside the fork.
  - The data: en.words.gz 652,744 bytes, de.words.gz 758,390, never lists 2,367 and 712. Generated by lists.py ship/never from the pinned Google Books counts and LDNOOBW (commit 5faf2ba4), each with NOTICE and SHA256SUMS.
  - One change from the measured rule: a known word outside the top 20,000 counts as the last of the top (no counts shipped for those; a count class would add about 285 KB a language). Measured with the bench: English everyday slips 1,657/23 against 1,696/24, news changes 24 against 28; German slips 1,643/31 against 1,687/33.
- 2026-12-21T13:57Z The floors, measured in the build machine with the shipped lists and the fetched dictionaries:
  - English: slips 49.3% corrected, 98.6% right; 0.24 changes per 10,000 words of the Tatoeba sample; 4.25 per 10,000 over our specs and decisions (218 changes, mostly software names in small letters: envd, restic, repart).
  - German: 51.2% and 98.2%; 0.64 per 10,000.
  - Floors set a little below. With the ratio loosened from 30 to 3, all three tests fail (seen).
  - The docs count needs the dictionary, so it is in the floors job, not the offline unit tests.
  - A correction takes 50 to 75 µs a word in a release build; a language loaded takes about 4 to 5 MB.
- 2026-12-21T13:59Z Pushed kit/t343-autocorrect-rule at 39edec22 (the first push, 12f7a546, was replaced 3 minutes in by a tidy-up). Waiting for the run: arm64, x86_64, macOS, the painter's compositor and the new autocorrect floors job all run, since the branch changes Cargo.toml, the lock and the workflow.
- 2026-12-21T14:27Z Run 50816744256 (39edec22): every job green but unit-pictures on both architectures, from one check. The canvas's examples test looks for the exact text 'cargo test -p kit-core -p kit-style-resolve -p kit-macros' in docs/ci.md, and I had put kit-autocorrect in the middle of it.
  - The floors job passed in 57 s; cargo test of the crate (16 tests) and the hashes passed in the unit job.
  - Fixed by putting the crate last in that command; pushed.
- 2026-12-21T14:58Z Run 50822288846 on 3ce3864d: green, every job on arm64, x86_64 and macOS.
  - autocorrect floors (arm64), 59 s: the four dictionaries fetched and matched; English 49.3% fixed, 98.6% right, 0.24 changes per 10,000; German 51.2%, 98.2%, 0.64; our docs 4.25 per 10,000. Same as in the build machine.
  - The unit job: 16 tests of the crate and the data hashes passed.
  - Stage 2 done on the branch; the fork patch is for the coordinator to read and push. Stage 3 waits for the coordinator's word.
- 2026-12-21T14:58Z checked: The rule as the study's careful variant, with its guards and the never-into list, and the measurement kept as its test with the study's numbers as floors
- 2026-12-21T14:59Z Stage 2 read by the coordinator: head 3ce3864d, run 50822288846 green on arm64, x86_64 and macOS, with the floors job (English 49.3% of slips fixed, 98.6% of corrections right, 0.24 wrong changes per 10,000 words; German 51.2%, 98.2%, 0.64).
  - The renderer patch (one added function that asks loaded dictionaries whether they accept words, never loading and never waiting) applies to the fork's head and matches its types; it is pushed with stage 3, which is the first thing to call it.
  - Not landed: the branch holds the first files in the repository under a licence other than MIT, which is the owner's call (D122). The question is put to the owner with both notices.
- 2026-12-21T14:59Z asked: The autocorrect rule is built and measured, and landing it brings in the first files in the repository that are not under MIT. May they go in? Shipped with the framework (about 1.4 MB): - Word frequency lists for English and German, made from the Google Books Ngram counts. Creative Commons Attribution 3.0. Needs a notice naming the source and what we changed; no share-alike. - A list of words the rule never corrects into (obscenities), from a public list by Shutterstock. Creative Commons Attribution 4.0. Same kind of notice. Test data only, never shipped (about 0.7 MB): - 16,000 sentences a language from Tatoeba, kept with their ids, to measure wrong changes. Creative Commons Attribution 2.0 France. Each folder carries a NOTICE file saying its files are not MIT, with the source, the licence and the changes. Without the lists there is no rule; without the test sentences the rule still works and one accuracy check measures on our own docs only. (1: Yes to all three, with the notices as written; 2: Yes to the shipped lists; no to the Tatoeba sentences in the repository (the check fetches them, or measures on our docs only); 3: Not yet: I want to read the notices and the licences first)
- 2026-12-21T15:00Z Stage 3 has the coordinator's word (2026-12-21 15:00): the fork patch is on patched as 87c72d6d (tag pin-2026-12-21k). Stage 3 on the same branch:
  - first move kit's pin to 87c72d6d and the patch from proposed/ to its place, so that the first run compiles accepted_in on arm64, x86_64 and macOS;
  - checks first and seen to fail; a canvas entry with a text area with autocorrect on and off, for the owner to type in;
  - nothing lands until the owner answers on the non-MIT files.
- 2026-12-21T15:05Z Stage 3, first push (53a5d41a, main merged in): kit's pin moved to 87c72d6d, the patch moved from proposed/ with its note, proving row and upstream row; the behaviour part autocorrect (second shard) written before the field corrects, expected to fail.
  - Finding for the owner: 'teh ' is not corrected by the measured rule. 'teh' is among the Books list's top 300,000 known words, as are recieve, thier, beleive and goverment: the protection that keeps names and slang also keeps the most common typos. The checks use 'becasue' instead, and check that 'teh' is left alone. Done-when 3's example needs the owner's word on this.
- 2026-12-21T15:06Z Finding by the agent, 2026-12-21: with the measured rule 'teh ' is not corrected, nor recieve, thier, beleive, goverment. Each is among the frequency list's 300,000 known words (common typos are frequent in print), and the rule never corrects a word the list knows, which is what protects names and slang.
  - Slips that are less common are corrected: becasue, whcih, abotu, peopel, wierd, tommorow.
  - The third Done-when item ('teh ' gives 'the ') does not hold with this rule. The coordinator asked for two variants to be measured on the same bench before the owner is asked: the protection lifted for a typed word the dictionary rejects when the candidate is far more frequent, and a short typo list of our own.
- 2026-12-21T15:12Z Stage 3: the second fork patch is written, kit/patches/rune/proposed/edit-spelling-corrector.patch (not yet pushed on the branch).
  - rune::edit::set_spelling_corrector: the edit model asks an installed corrector when a word ends (space, Return, closing punctuation; not an apostrophe), puts the answer in as its own undo step; never in a secure field, with several carets, in code, or during a composition.
  - Backspace right after a correction gives the typed word back, keeping the space, and that word is not corrected again in that place.
  - Applies with git apply --check on 87c72d6d and on the port's tip 43560130; cargo check -p rune-edit passes at 87c72d6d with it applied.
  - Kit's side: kit-autocorrect gained correction_in (several languages: any dictionary that accepts the word keeps it; two rules that disagree correct nothing), with an offline test; 14 offline tests pass in the build machine.
  - backend-rune's glue (src/autocorrect.rs) and the launcher's KIT_AUTOCORRECT_DIR are written; they need the edit patch in the pin to compile, so they wait for it.
- 2026-12-21T15:15Z Measured variants A and B against the shipped rule on the same bench (coordinator's request; measurement only, no change to the rule).
  - EN, wrong changes per 10,000 on news / web / wikipedia / tatoeba / our docs: shipped 0.41 / 1.47 / 0.65 / 0.22 / 4.25; A-1000 0.87 / 2.36 / 1.54 / 0.41 / 5.67; A-5000 1.58 / 3.14 / 2.41 / 0.52 / 11.46; A-20000 4.52 / 5.18 / 5.94 / 1.24 / 19.76; B-1000 0.73 / 2.29 / 1.43 / 0.34 / 5.12.
  - Slips fixed: about 52% shipped, about 58% for every variant; precision falls from 98.1% to 97.0-97.5%.
  - DE behaves the same way: news 0.74 shipped, 2.18 A-1000, 1.63 B-1000.
  - Classics: the shipped rule fixes only definately. A-1000 and B-1000 add teh, thier, beleive, goverment, untill, adress and begining. seperate and occured need A-5000 or B-100. No variant fixes recieve (relieve is too close) or wich (with or which).
  - The costs are words the dictionary does not know: wifi->wife, perf->per, musl->must, and in our docs renderer->rendered (264 times at A-5000). A-20000 also turns British spellings into American ones. The B lists also hold names and fragments (amd->and, couldn->could). They would need filtering before anyone could review them line by line.
  - The scratch tool and the lists are in build/t343, untracked.
- 2026-12-21T15:35Z Stage 3, the common misspellings (coordinator's #818, #828):
  - Measured on the bench: lifting the protection of known words outside the top, into the first 1,000 words (A-1000), fixes teh, thier, beleive, goverment, untill, adress, begining, but changes wifi to wife and util to until. The same restricted to a swap or a doubled letter (A-1000-T2) keeps six of them (not goverment), with wrong changes at the shipped level (EN news 0.42 against 0.41 per 10,000; our docs unchanged at 4.25).
  - A-5000 and above are ruled out by our own docs (renderer to rendered 264 times).
  - Table, classics and costs written into docs/proposals/autocorrect.md, section 2.7.
  - The crate has both as variants (CommonSlips, CommonTypos), off by default, with floors of their own; the canvas entry 'Text fields: autocorrect' switches the process between them (a dev setting, to go once the owner chooses).
  - Committed 767532c4, not pushed yet: the first run is still in its behaviour jobs.
- 2026-12-21T15:39Z Stage 3: the follow-up patch revised at the coordinator's reading (67330ec6): the corrections lock is held across no call into a model, since the new drop takes it.
  - The stand-in program (outside both repositories) drives the patched edit model through 29 cases, all passing; a model dropped inside the restore's own substitution could not be constructed from outside, and the note says so.
  - First run (50829632940, 53a5d41a): builds green on arm64, x86_64 and macOS; behaviour-2 arm64 failed exactly on the autocorrect corrections written first (the field did not correct yet), the unchanged checks passed.
- 2026-12-21T16:19Z Stage 3, run 50837163406 on e58541fd (pin 4aa22e07): builds green on arm64, x86_64 and macOS; behaviour-2 arm64 failed only on the area's first correction: the first 'becasue ' was left alone and the second corrected, because the lists and the checker's dictionaries began loading on the first word. input-correct, input-undo (patch 2), input-stale and every unchanged field passed.
  - Fixed in the backend: the thread that reads the languages also loads the dictionaries (one check) and the lists as soon as a field that corrects is drawn. Pushed with the fix.
- 2026-12-21T16:48Z checked: Typing 'teh ' in a text area gives 'the '; Undo and Backspace right after give 'teh ' back; nothing is corrected in a composition, a secure field, a search field or a field set to check or off: behaviour checks through the real input path, written first and seen to fail
- 2026-12-21T16:48Z Stage 3 green: run 50844507533 on 93f772d8 passed every job on arm64, x86_64 and macOS; the behaviour part autocorrect passes through the real input path (corrects, Undo and Backspace give the typed word back, not again in place or after Undo, stale place shown, nothing in check, off, secure or search fields).
  - Loads, measured in the build machine (aarch64): the English lists 16 to 17 ms and about 6 MB resident, German 19 ms and 7 MB; the en_US dictionary 3 ms and 3 to 5 MB; the de_DE_frami dictionary 24 ms and 24 to 26 MB.
  - A word typed before they are loaded is left alone, never corrected late: the field asks only when the word ends (a test in the crate).
  - 53f6ed26 loads the lists ahead only on Linux (on macOS the rule cannot ask the checker, so it never reads them); run pending.
  - behaviour-2 arm64: 21m45s here against 21m11s on main's latest green run (50838123401): the autocorrect part adds about 45 s.
- 2026-12-21T16:48Z A caution on Done-when 3, which I ticked: its example 'teh ' is corrected only by the variants (Common Slips Too, Common Typos Too), not by the default rule, which leaves 'teh' alone because the list knows it. The checks prove the item with 'becasue '. Whether the default changes is the owner's choice in the canvas.
- 2026-12-21T16:49Z Stage 3 green: run 50844507533 on 93f772d8, every job on arm64, x86_64 and macOS, the autocorrect part through the real input path. The first run on the full pin had failed on a real fault: the first slip typed in a field was left alone because the lists and dictionaries began loading when the first word was asked about; fixed by loading ahead.
  - Measured by the agent in the build machine (aarch64, release): English lists 16 to 17 ms and about 6 MB resident, German 19 ms and 7 MB; dictionaries en_US 3 ms and 3 to 5 MB, the German one 24 ms and 24 to 26 MB. A word typed while they load (20 to 50 ms) is left alone, never corrected late. The autocorrect part adds about 45 s to behaviour-2, which is itself now about 21 minutes on main, not 14 to 15.
  - Ruled by the coordinator: the load ahead starts at the first keyboard focus of a field that corrects, not when it is drawn, so a window whose field is never used does not pay the memory.
  - Found by the coordinator before setting up the preview: on macOS our rule never runs (D216: Apple's correction there), so the owner cannot choose a variant by typing in a preview on the Mac as the entry's note invites. Asked of the agent: the cheapest honest way to try the three variants on the Mac.
- 2026-12-21T16:54Z Stage 3, at the coordinator's rulings (#876), pushed cea3652a:
  - The loads (languages, the checker's dictionaries, the lists) start at the first keyboard focus of a field that corrects, not when it is drawn: a window whose fields are never used pays nothing. The behaviour check types its first word at once after the click.
  - On macOS the renderer has no autocorrection of Apple's on the desktop, and our rule cannot ask the system's checker, so nothing corrects there. For the owner's preview, a dev setting (T343) lets the canvas entry stand the word lists in for the dictionary on a Mac while it is shown; the entry's note says so. Never on our OS.
  - Measured earlier: lists 16 to 19 ms and 6 to 7 MB a language; en_US dictionary 3 ms and 3 to 5 MB.
- 2026-12-21T16:55Z Found while preparing the preview: on macOS nothing corrects today. The renderer has no Apple autocorrection on the macOS desktop, so D216's 'on macOS the correction is Apple's' is not built; the left area only marks words through the system's checker. To bring to the owner with the variant choice: build Apple's correction on macOS as its own task, or run our rule there too.
  - For the owner's trial on the Mac the agent built a dev-only stand-in (cea3652a): while the entry 'Text fields: autocorrect' is shown, our rule runs with the word lists standing in for the dictionary, and the entry's note says so. Not yet run on a Mac; asked to be proven once on the macOS test machine before the preview is set up.
- 2026-12-21T17:06Z On the coordinator's request (#881): the canvas entry's stand-in is to be proved once on the macOS test VM, through real key events, before the owner's preview.
  - Started at 17:05Z: a clone of the branch and one build of the native module, niced, in a folder of my own there. Nothing else runs in parallel.
- 2026-12-21T17:21Z The canvas entry on the macOS test VM, through real key events (17:05Z to 17:25Z). One native-module build took 241 s; two short rebuilds of 69 s followed for a fix and a diagnostic line.
  - First finding: nothing was corrected on the Mac. Typing reached the corrector, but the system's checker names no languages there (the renderer lists none on macOS, which finds each text's language itself), so the rule had none to work in. Fixed in 8f58b827: the stand-in corrects English.
  - The six results in the area that corrects, read back through inspect. becasue becomes because under all three forms. teh stays under As Measured and becomes the under Common Slips Too and Common Typos Too.
  - The area set to check left becasue as typed, marked by the system's checker.
  - The entry's note now also says that nothing is corrected on a Mac outside it, because the system's own correction is not built yet (D216).
- 2026-12-21T17:24Z The Mac stand-in proven on the macOS test machine by the agent (real key events in a real canvas window, the field read back through inspect; picture read by the coordinator). The first try found a fault: typing reaches the corrector, but the renderer lists no spell languages on macOS, so the rule had no language; fixed (8f58b827: the stand-in corrects English).
  - Results in the area that corrects: As Measured: becasue to because, teh stays. Common Slips Too: becasue to because, teh to the. Common Typos Too: the same two. The area set to check left becasue as typed, marked by the system's checker.
  - Cost on that machine: one build of 241 s and two of 69 s, nothing in parallel; its folder is 14 GB by the file system's count, mostly shared clones. Run 50851477480 on cea3652a green on all three platforms; a run on 8f58b827 in progress.
- 2026-12-21T17:28Z The entry's note is now seven short lines that wrap inside the stage, at the coordinator's request (296c289b, [skip ci]). Checked with an off-screen render on the macOS test VM.
- 2026-12-21T17:31Z preview: canvas kit/t343-autocorrect-rule: Text fields: autocorrect
- 2026-12-21T17:31Z Preview set up by the coordinator on the branch at 296c289b (the worktree's Mac module built, 162 s; the entry rendered off-screen from it on the owner's Mac, 0 failed), and the first iteration posted with the three choices and the macOS gap. The licence question stays the task's Choice.
- 2026-12-21T22:33Z Run 50857390091 on 8f58b827 (the macOS stand-in corrects English) passed every job. The head is 296c289b, a [skip ci] commit on top of it that changes only the entry's note. The comment placement fixed in the last edit is in 296c289b. Waiting for the owner's first message in the thread.
- 2026-12-22T12:42Z answered: option 1 (Yes to all three, with the notices as written); We'll have a page in the settings, or about or something with all the notices.
- 2026-12-22T12:44Z The owner answered the licence question, 2026-12-22T12:42Z: "Yes to all three, with the notices as written; We'll have a page in the settings, or about or something with all the notices."
  - Recorded as D221 on main. The agent now lands the rule with As Measured as its default: its renderer patches to the coordinator for the fork, main merged, a run on both architectures. The choice between the three variants stays open in the thread.
- 2026-12-22T12:48Z Landing, at the coordinator's word (As Measured stays the default; the variant choice stays a design round). Merged main at a91862aa and pushed, with [x86_64].
  - Main's renderer pin cb0f6aa1 already carries the three spell patches, ported as abdd0afa, 9f58fe70 and 525c3242, so no new fork commit is needed. Type-checked in release against it: kit-node-host, kit-backend-rune and kit-autocorrect, no new warnings.
  - The autocorrect part is now its own file, parts/405-autocorrect.sh, in shard 1. The floors job is placed in the workflow's new plan.
  - Cargo.lock: main's, plus kit-autocorrect and its test dependency spellbook 0.4.2 (with foldhash), added by cargo.
  - The crate's README links D221. kit/docs/changes.md has a New entry.
- 2026-12-22T13:23Z Run 51061535241 on a91862aa (main merged, main's pin cb0f6aa1) passed every job on arm64, x86_64 and macOS.
  - The autocorrect part: 15 of 15 PASS on both architectures, 13 s on arm64 and 12 s on x86_64, in shard 1.
  - The job 'autocorrect floors (arm64)': 0m58s, 9 floor tests passing with the fetched dictionaries.
  - Behaviour shards, arm64: 9m15s to 9m54s.
- 2026-12-22T13:24Z checked: The patches are on the fork with their notes and proving checks, and in the port's table
- 2026-12-22T13:24Z Landed on main as 21acae15, from a91862aa, on run 51061535241 read by the coordinator.
  - All 15 autocorrect lines PASS on arm64 and on x86_64 with the same values; shards PASS 332 / 349 / 572 / 457 on arm64 with 0 FAIL; the floors job passed its 9 tests (English and German, three variants).
  - The landed tree is the run's tree plus what main gained meanwhile: the scroll curve's default (T404, four files of the compositor and its checks, green on main's own run) and documents. Main's run on the merge is the check of the two together.
  - The three renderer patches were already in main's pin; their files and notes are now beside the others.
  - The task stays open for one thing: which of the three variants is the default (As Measured today), the owner's to say in the thread.
- 2026-12-22T15:03Z Main's run 51068646038 on the landing commit 21acae15 read by the coordinator: every job passed on arm64, x86_64 and macOS. On x86_64: 2,515 PASS lines over its six test jobs, no FAIL; the autocorrect part's 15 lines pass; 10 UNJUDGED, all the parts that need our compositor's binary, which x86_64 never gets (the documented gap, kit/docs/ci.md).
- 2026-12-22T16:43Z Stages 2 and 3 are on main (21acae15), read on main's run. What stays open is the design round's question in the thread (which of the three variants is the default), waiting for the owner since iteration 1; no agent is at work on it.
- 2026-12-22T16:43Z Landed on main as 21acae15 (the coordinator). The one thing still open is the owner's variant choice in the thread. I'm listening on it while I work on T480.
- 2026-12-22T18:23Z Nothing is stuck here: the round waits for the owner's choice of the default variant, and its agent is meanwhile on a small job for the image's task (the resolver guard, T257).
- 2026-12-22T18:24Z Still landed (21acae15). Waiting only on the owner's variant choice in the thread; meanwhile on T257's guard for the kit coordinator.
- 2026-12-22T20:04Z blocked: Landed (21acae15). Waiting on the owner's variant choice in the thread; nothing to do until it comes.
- 2026-12-23T06:14Z preview: canvas kit/t343-variant: Text fields: autocorrect
- 2026-12-23T06:14Z The owner got 'could not open' from Open Preview: the preview named kit/t343-autocorrect-rule, which landed and is checked out in no worktree. The preview now names kit/t343-variant (from main at 29cb0a60, in the spell-check agent's worktree), for the variant round; said so in the thread.
- 2026-12-23T06:22Z The owner chose the variant in the thread:
  - Owner, 2026-12-23: "Correcting wifi into wife is never acceptable. So I wouldn't do common typos. Common slips sure. Ideally we would have an AI model so that we can understand context and correct with the sentence and not at the word level."
  - So the default becomes Common Slips Too (A-1000-T2). wifi to wife is A-1000's (Common Typos Too) only; under Common Slips Too wifi is left alone (proposal, the cost of each variant).
  - The dev switch goes with the choice (kit/docs/proposals/autocorrect.md). The change comes after T639, unless the coordinator orders otherwise.
  - Correction from the sentence's context (a model) is for the coordinator to place: not this task.
- 2026-12-23T06:34Z The owner's choice is written on kit/t343-variant (95b68fa6, not built yet): Common Slips Too is the rule's one form.
  - The two other forms, their switch in the canvas and the dev setting behind it are gone; the entry's note says what is corrected (teh, untill) and what is not (wifi, perf).
  - The floors hold the chosen form's figures, and a new floors test holds the words the choice was made on, with the real dictionary: teh, thier, untill, adress, becasue corrected; wifi, perf, musl, util, txt, goverment left.
  - The Mac stand-in stays in the canvas entry, since the question of macOS (Apple's correction, or our rule there) is not answered yet: without it the entry would correct nothing on a Mac.
  - Next: one remote job after T639's (crate tests, floors, the behaviour part).
- 2026-12-23T06:48Z The chosen rule is built and checked on kit/t343-variant at 1def6575 ([skip ci], no workflow run yet).
  - Crate tests all pass. The floors pass with the real dictionaries: English 50.5% of slips fixed, 98.6% of corrections right, 0.24 changes in 10,000 words of correct text; German 52.4%, 98.2%, 0.71; our own docs 3.84.
  - The words of the choice, with the real dictionary: teh, thier, untill, adress and becasue corrected; wifi, perf, musl, util, txt and goverment left.
  - Typed through the keyboard: 'teh ' becomes 'the ', 'wifi ' stays; the autocorrect part passes its 16 lines and spelling its 14.
  - Seen to fail: with any slip allowed into a common word, two tests of the rule fail, wifi's among them.
  - The first job failed on a test of the shipped lists that still held the old rule ('becuase' left alone); it now expects 'because'.
  - Not checked: the canvas entry on a Mac (its Rust changed, so the next Open Preview builds the module first, 162 s last time), and macOS at all.
- 2026-12-23T07:28Z main (1d35177c, with T639 landed) is merged into kit/t343-variant, now at dcf71d56, pushed [skip ci]. The type checks and the components' Node tests pass; the coordinator starts the workflow run, the first build of the two together.
- 2026-12-23T08:19Z The owner's choice landed on main as 1741ad7a: 'teh' becomes 'the', 'wifi' stays. My branch's autocorrect files and main's are the same.
  - My scratch files for it are removed. The branch stays, since the thread's preview opens it.
  - Still open for the owner in the thread: macOS, Apple's own correction or our rule there too. I am still listening on the thread.
- 2026-12-23T09:58Z The owner closed the round in the thread, 2026-12-23: "Ok thanks."
  - Answered with a note that the choice is on main (no reply needed).
  - It does not answer the macOS question (Apple's own correction as its own task, or our rule there too), asked twice in the thread. Passed to the coordinator to place as its own question; nothing in this task waits on it.
- 2026-12-23T09:59Z done

## Result

Common slips are corrected as you type ("teh" becomes "the"); a real word such as "wifi" is never changed into another. The owner chose the rule on 2026-12-23 and closed the round.

Correction from the whole sentence by a model is in the kit plan for later, in the owner's words. On macOS, Apple's own correction (D216) is a task of its own.

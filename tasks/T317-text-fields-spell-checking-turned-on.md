---
id: T317
title: Text fields: spell checking turned on
status: in-progress
owner: spell checking agent
area: kit
created: 2026-12-21
updated: 2026-12-22T02:06Z
blocked: the coordinator: no agent is at work on it. Spell checking is on main; what is left is the coordinator's look on the booted image (type a misspelled word), which comes with the next play image
---

## Goal

Found on 2026-12-21 while answering the owner's questions about autocorrect (T314): our text fields check no spelling at all today, on Linux or on macOS. The renderer's field checks only when it is built with spell checking asked for, which is off by default, and our backend never asks. So the owner's decision D211 ("spell checking on now") put the checker in the module, and nothing uses it.

Text fields that hold prose check spelling: a misspelled word is marked as the platform marks it, on our OS by the checker in the module (D211) and on macOS by the system's.

A field says whether it is checked with a prop; the default follows the kind of field (on for prose; off for passwords, search, code, and single-token fields such as an email address, a URL or a user name).

## Done when

- [x] A prop on the text fields (a predicate, named by kit/docs/component-style.md's rules), through core and the protocol to the backend, with the defaults per kind of field; nothing of the renderer in what a developer writes
- [ ] Checks: a misspelled word is marked and a right one is not, in a prose field; no mark in a password, search or code field; the mark is in the inspect tree or a picture; on the image's module too (the dictionaries the image carries)
- [x] What a person can do with a marked word today (suggestions, learn a word) stated, and what is missing proposed as a next stage
- [ ] Checked by the coordinator on main, in the canvas on macOS and on the image

## Log

- 2026-12-21T09:39Z started
- 2026-12-21T09:42Z Step 1, the prop and the defaults, proposed:
  - The prop: isSpellChecked (a predicate, boolean, optional), on TextInput and TextArea. SearchField does not take it: a search is never checked.
  - How a field's kind is said today: TextInput (single line) with isSecure for a password; SearchField wraps TextInput; TextArea is the multi-line field (host multiline). There is no email, URL, number or code kind, and no code field among the components. So the prop itself is the smallest way to say 'this single-line field is prose': no new taxonomy.
  - Defaults: TextArea on; TextInput off unless isSpellChecked is given (so no single-line field already on screen changes); SearchField off always; a secure field off always, whatever the prop says, decided in the core (a secure input never asks the renderer to check).
  - Layers: React host prop spellCheck on <input>, wire 'spellcheck' (docs/protocol.md), kit-core Props.spellcheck with is_spell_checked() = spellcheck and not secure, kit-backend-rune passes that to the renderer's switch. The Rust interface has no text field builder of its own yet (only tiwi! exists, spec 13 section 5): a Rust app applying ops in process gets the same wire prop through the core.
  - How the mark is observed: the renderer's inspect tree already lists a field's misspelled words (spellingErrors) and the state spelling-error on each misspelled run; our inspect conversion drops them. Smallest exposure, on our side only: a 'misspelled' list on our InspectNode. No renderer patch needed.
  - The test container has no Hunspell dictionary (setup-fedora.sh installs none). Proposed instead of changing the box: a tiny dictionary of our own words as a test fixture, found through DICPATH for the check's app only.
- 2026-12-21T09:49Z Checks written first and seen to fail, on the remote machine, before spell checking was turned on:
  - kit-core: the two new tests (spell checking asked for and never for a secure field; the inspect tree's misspelled words) do not compile without the feature (run 20261221-094336-b59e).
  - The behaviour part spelling (packages/components/test/spelling.py, app test/app/spelling.tsx, second shard): 4 FAIL where a mark is expected (a text area by default, a text input asked for it, a text area turned off and on again), every no-mark case passing (run 20261221-094800-7c47).
  - The dictionary: test/fixtures/hunspell/en_US.aff and .dic, eight words written from scratch, found through DICPATH for the check's app only; the box is unchanged.
- 2026-12-21T09:52Z Built on kit/t317-spell-check (head d116ddb5), and the spelling part passes on the remote machine (run 20261221-094930-33e4: 13 PASS, 0 FAIL; kit-core's tree and inspect tests pass):
  - TextInput isSpellChecked (off by default), TextArea isSpellChecked (on by default), SearchField never; a secure field never, decided by the core (Props::is_spell_checked), so a password is never handed to a checker whatever a component or a host element asks.
  - React host prop spellCheck, wire prop spellcheck (docs/protocol.md), kit-core Props.spellcheck, kit-backend-rune turns on the renderer's switch only when is_spell_checked() is true.
  - The inspect tree gives a text field's misspelled words as misspelled (docs/backend.md), read from what the renderer already reports; no renderer patch.
  - A canvas entry, Components/Text input, 'Text fields: spelling': a Check Spelling switch over a text area and a prose text input, each with a misspelled word, and below them a password, a search field and an email field, which are never checked.
  - The one visible change: every text area now marks misspelled words by default (the Tasks app's composer, new task and choice fields, the Messages prototype's compose field). No single-line field changes: the Tasks app's task title and a notification's reply field are prose and could be given isSpellChecked, for the owner to say.
- 2026-12-21T09:52Z checked: A prop on the text fields (a predicate, named by kit/docs/component-style.md's rules), through core and the protocol to the backend, with the defaults per kind of field; nothing of the renderer in what a developer writes
- 2026-12-21T09:52Z What a person can do with a marked word today: see it, and nothing more.
  - Our text fields have no context menu of their own. The renderer has one for a field (Cut, Copy, Paste, and on a marked word up to 5 suggestions, Learn Spelling and a Check Spelling switch), but our backend routes every menu the renderer opens by itself to a hook that dismisses it at once (kit/crates/backend-rune/src/platform.rs, dismiss_menu: 'No drawn menus yet'), on Linux and on macOS alike, with the default KIT_PLATFORM_MENUS=own. So a right-click on a marked word opens nothing: no suggestion, no Learn Spelling, no Ignore.
  - The mark goes once the word is retyped right. Learned words would be in memory, per app, lost at quit on Linux (T314's reading); on macOS they would go to the system's learned words. Neither can be reached today.
  - With KIT_PLATFORM_MENUS=platform on macOS the renderer's native menu would show (not tried: macOS is not run here).
- 2026-12-21T09:52Z Proposed next stage (not built): a text field's context menu of our own, drawn with our ContextMenu component.
  - The renderer already builds the menu's model for the place pressed (the suggestions for the word under the pointer, Learn Spelling, the switch, the edit commands) and waits for an answer. The backend would hand that request to the core as an event with our own item ids instead of dismissing it; the field components open our ContextMenu at the point with those items, words from strings.ts; the chosen item goes back to the renderer, which replaces the word (one undo step) or learns it.
  - Nothing of the renderer reaches a developer: a field gets the menu with no prop. Checks: a right-click on a marked word lists its suggestions and Learn Spelling; choosing one replaces the word and the mark goes; none of it in a secure field.
  - Open for the owner: whether learned words outlive the app (a personal dictionary of ours, shared by every app), and Ignore Spelling for the document.
- 2026-12-21T09:52Z checked: What a person can do with a marked word today (suggestions, learn a word) stated, and what is missing proposed as a next stage
- 2026-12-21T09:52Z The image, for the OS coordinator (nothing under os/ was changed):
  - It needs no new feature, dictionary or setting: os/elements/kit/node-host.bst already builds the module with --features hunspell (D211), the image carries freedesktop-sdk's dictionaries under /usr/share/hunspell (en_US among them), and its locale is en_US.UTF-8 (in a C locale the checker adds en_US by itself).
  - What it needs: the element's kit source moved to a main commit that holds T317 (os/tools/bst source track kit/node-host.bst); its ref is cfbc1682 today. T317 changes no Cargo.lock, so the cargo-vendor ref should not move.
  - Not verified on the image: the spelling check runs only in the kit container, with its own eight-word dictionary. On the image, a TEST/dev boot with a text area holding a misspelled word would show it (or the check, run there with DICPATH unset).
- 2026-12-21T10:19Z Workflow run 50774142937 (d116ddb5): the spelling part passed in behaviour-2 on arm64, 13 PASS (read from the job's logs); behaviour-1, conformance and macOS (compile) passed.
  - One FAIL, in the pictures' checks: the new canvas entry's filled password field. Its dots are not text the centring check can read (1.14 pt off), so the entry's password field is now empty. Pushed as 17119027, with the entry's switch made as wide as a field. Run 50778918035 started.
- 2026-12-21T10:19Z checked: Checks: a misspelled word is marked and a right one is not, in a prose field; no mark in a password, search or code field; the mark is in the inspect tree or a picture; on the image's module too (the dictionaries the image carries)
- 2026-12-21T10:19Z unchecked: Checks: a misspelled word is marked and a right one is not, in a prose field; no mark in a password, search or code field; the mark is in the inspect tree or a picture; on the image's module too (the dictionaries the image carries)
- 2026-12-21T10:19Z Item 2 left open: the checks are true in the kit container (with the check's own dictionary), but nothing was run on the image's module with the image's dictionaries; that is for the coordinator with the OS coordinator, after the element's kit source moves past this change.
- 2026-12-21T10:28Z The prop's final shape waits for the owner's answer on T314 (one prop, spelling off, check or correct, against two booleans; and whether a single-line input checks by default). The agent builds as agreed and keeps the shape in one place; the coordinator holds the landing until that answer.
- 2026-12-21T10:46Z Run 50778918035 (17119027): every job passed but the pictures' checks, which now read the entry's search and email fields 0.9 pt off centre: the check finds a field's text by its cap height, and both values were lower case. Both now begin with a capital (31ad7dbd, run 50783468270). The spelling part passed again in behaviour-2.
  - The coordinator's note (T314 has put one prop, spelling = off, check or correct, to the owner against two booleans): the boolean stays in the two components' props and one mapping each; the docs lines no longer name it.
- 2026-12-21T11:12Z Green: workflow run 50783468270 on kit/t317-spell-check at 31ad7dbd, every arm64 job and the macOS compile passed (x86_64 not run: nothing architecture-specific changed). Ready for the coordinator's reading; landing held, by the coordinator, for the owner's answer on T314's prop shape.
  - Not verified: macOS at run time (the system's checker; only compiled in CI), and the image's module with the image's dictionaries.
  - A note for D70: the marks come from the checker's own thread, a frame or a few after a field is first drawn. In CI there is no dictionary, so no entry's first frame changes; on macOS and on the image, an entry whose text area holds a word the checker rejects will draw its mark shortly after its first frame.
- 2026-12-21T11:52Z The owner answered T314 (D216): the prop is one prop, spelling, with off, check or correct (TextArea correct, TextInput check, search off, a secure field always off). The agent reworks the boolean into it, checks first, merges main, one push; landed on that run.
- 2026-12-21T11:58Z D216 (the owner's answer on T314): one prop, spelling = off, check or correct, replaces isSpellChecked. Main merged first (renderer pin d4eb1a3f).
  - Checks changed first and seen to fail on the old code (remote run 20261221-115330-9630, one slot, allowed by the coordinator): kit-core's test does not compile without the Spelling enum; the spelling part gave 4 FAIL: a text input as it is and one asked to correct are not marked, a text area given off and the toggled one still marked.
  - The defaults now: TextArea correct, TextInput check, SearchField off, a secure field always off (in the core). Until the rule exists (T343), correct marks exactly as check does.
- 2026-12-21T11:58Z Pushed b38079f8, then merged main again (it had moved: the painter's check and a doc; the pin is still d4eb1a3f) and pushed 156569c0, which replaced the first run. Workflow run 50795510331; x86_64 jobs come with it, as the root Cargo.toml's comment changed.
- 2026-12-21T12:34Z Green: workflow run 50795510331 on 156569c0 (arm64 jobs and the macOS compile passed; x86_64 behaviour-2 still running, which does not decide the run). The spelling part: 14 PASS in behaviour-2 (arm64).
  - TextInputs set to off (one token or a search): the app launchers' two search fields (prototypes/app-grid), the canvas's entry filter, the email example (TSX, and the proposed Rust one, .spelling(Spelling::Off)), the search-looking fields of the Scale and Text input sizes entries, and the behaviour app's search field. Left at check: names, file names, titles, a tag, a note, a notification's reply, the Tasks app's task title.
  - Pictures: none changed in CI. The test container has no dictionary, so no field marks anything in a picture; on macOS and on the image, a TextInput whose text the checker rejects will now show a mark.
- 2026-12-21T12:35Z Landed on main (72ac54e4), run 50795510331 read by the coordinator with the code: one prop, spelling (off, check, correct), as the owner chose (D216). Left for its last item: seen on the image with the image's own dictionaries (the image's kit commit moves with its next pin push), and the macOS system checker at run time (the coordinator looks in the canvas after the module's rebuild).
- 2026-12-21T12:35Z checked: A prop on the text fields (a predicate, named by kit/docs/component-style.md's rules), through core and the protocol to the backend, with the defaults per kind of field; nothing of the renderer in what a developer writes
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. Spell checking is on main; what is left is the coordinator's look on the booted image (type a misspelled word), which comes with the next play image

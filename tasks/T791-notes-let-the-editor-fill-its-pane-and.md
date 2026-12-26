---
id: T791
title: Notes — Let the editor fill its pane and return to the saved caret
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-26T08:37Z
parent: T496
preview: canvas kit/t791-document-text: Components/Document/Document title and text (compare)
---

## Goal

The Notes sample in T496 uses TextArea with a fixed maximum line count. At 860 × 550 the field ends midway down the document pane. Resizing leaves a large gap. A new note also needs focus without a second click.

## Thread

- 2026-12-23T14:59Z agent, iteration 1: A page to write on, for Notes: a large title and the text under it, with no box around either. The text fills the page and scrolls inside.
  - Look at the sizes, with the switches above the window. I recommend title 24, text 15 and the macOS line. Looser gives each line about 3 points more.
  - Look at the focus. A text field normally has our ring around it while you type. Here only the caret shows it, because the page has no edge to draw a ring around. This is an exception to your rule for text fields.
  - Try New Note: you should be able to type the title at once, and Return should go to the text. I have checked pictures only. Typing and clicking are still waiting for a test, so tell me if something feels wrong.
  - your turn: which title size, text size and line, and is the caret alone enough?
- 2026-12-23T15:54Z agent: Typing and clicking are tested now, on Linux: New Note, Return, undo, scrolling and the save warning all work. One thing changed since the first version: a note opens with its caret at the start of the text, so Return in the title no longer jumps to the end of a long note. Nothing changed in the look, and the three questions above are the same.
- 2026-12-26T08:34Z owner: 1. I'm not really sure when a "couldn't save" would be needed. The design of the app will be local first. It's saved locally, with some CRDT sync behind the scenes, so "failed to save": isn't really a failure mode.
  - 2. Title 24 is good.
  - 3. Text 14 with our standard (macOS) line height is good.
  - 4. Let's make sure to have robust auto-lists on dash and on numbers. It's frustrating when these don't work well. Also a button to start a task list.
  - Also, new note can just be an icon. We'll need a search bar.
- 2026-12-26T08:34Z agent, state: seen
- 2026-12-26T08:37Z agent, state: Read. The page becomes one editor whose first paragraph is the title. Working on it, with lists on dash and on numbers

## Done when

- [ ] Try a document field that follows the available height and scrolls internally. Let Notes move focus to a new note.
- [ ] Expose and restore selection and scroll position per note without applying late changes to another note. Review the design with Apps before visual checks.

## Log

- 2026-12-23T14:39Z T496 and T854 measured a 220-point gap below the body at 860 × 550. A large title and a plain document body need editable styles. Can a document title and a plain body share the current controls with native scrolling and fill the available height? The first design can wait on caret restoration.
- 2026-12-23T14:49Z started
- 2026-12-23T14:52Z assigned: t317-spell
- 2026-12-23T14:53Z Started on kit/t791-document-text, from main. The design is sent to both coordinators.
  - Two components of their own, DocumentTitle and DocumentText: most props of TextInput and TextArea mean nothing in a document.
  - No box and no ring. The text field takes the height that is left and scrolls inside.
  - Focus on a new note by ref, called once by the app when it makes the note. A standing switch would take the focus from the list later.
  - Tried off screen on main's module: under a 60-point title in a 400-point pane, the field of a short text is 340 points tall, and 40 lines scroll inside it. TypeScript only.
  - The caret and scroll position of each note are a second step, which needs Rust.
- 2026-12-23T14:57Z First version pushed, 2a5cbb519 on kit/t791-document-text, no workflow run.
  - It has the two components and five canvas entries, in a window like Notes at 860 × 550 and 600 × 390, with a save warning in one.
  - Types and the style rules pass, and the entries are drawn off screen in light and dark.
  - Found on the way: a one-line field with no focus style gets the renderer's default ring. Both components now turn it off, which our rules allowed only for lists and menus. The owner is asked about it in the round.
  - Queued on the build machine (20261223-145729-0b2e): a press near the bottom of a short note, Return from title to text, New Note, undo between notes, scrolling, the ring.
  - Apps has the revision for an off-screen trial in Notes.
- 2026-12-23T14:59Z preview: canvas kit/t791-document-text: Components/Document/Document title and text (compare)
- 2026-12-23T14:59Z The design round is ready: Open Preview shows one entry with switches for the title, the text, the line, the window and a save warning.
  - It opens with no install and no build: packages are current and main's module is in place.
  - Drawn off screen in light and dark, and looked at. No window was opened.
  - The owner is asked for the sizes, the line, and whether the caret alone is enough to show the focus.
  - The trial with real input is still in the build machine's line.
- 2026-12-23T14:59Z Read ahead for the second step, the caret and scroll of each note. Nothing is written yet.
  - Restoring the caret needs nothing new: a field already takes a starting selection (T639), used at its first focus. A press places its own caret.
  - Missing in Rust: the text's box takes no starting scroll offset and reports none, and a field does not report its selection. The backend already holds both a field's editor and a scroll view's offset, so this should need no change to the renderer. That is from reading the code, not tried.
  - Open: a caret moved by the arrows or a press may give the backend no event to report. If so, the position is read by code when the app leaves the note, and a quit has to be covered too.
- 2026-12-23T15:01Z The second step has begun, with the coordinator's word, on a branch of its own (kit/t791-caret, from main).
  - Notes was tried with the first version by the Notes agent, off screen: 16 drawings looked at, title, text and warning hold at both sizes.
  - They ask for a case my trial lacked: the warning appearing while the person types at the end of a long note. It is added to the next trial.
  - The renderer tells of selections in read-only text only, not of a field's caret, so our backend has to notice it.
  - One way to report the caret is proposed to T873's agent: the shape the starting selection already has, one event and one request. Not agreed yet.
- 2026-12-23T15:06Z The second step is written on kit/t791-caret (914acf1fd, from main) and its first hosted run is started. Not compiled before that.
  - One shape for the caret, agreed with T873's agent and approved by the coordinator: { start, end }, told by onSelectionChange and asked with native.caret. T873 adds the caret's place on screen and an insert.
  - A secure field tells nothing and answers nothing.
  - A multi-line field takes a starting scroll offset and tells how it scrolls.
  - The check drives a running app: typing, arrows, a press, undo, an emoji, a secure field, and leaving a long document and coming back.
  - The components do not use it yet: that waits for the first step's design.
- 2026-12-23T15:19Z The first trial with real input stopped at once, by a fault in the trial script: it looked for the page by a name the running app does not list. Nothing about the title or the text was learned.
  - The script is fixed, and every name it uses was checked against a real drawing's tree.
  - The case Notes asked for is added: the save warning appearing while the person writes at the end of a long note.
  - Queued again: 20261223-151926-f722.
- 2026-12-23T15:38Z The second step's first hosted run (51364226548, at 914acf1fd) compiled on Linux and macOS. It is red, with two failures.
  - field-caret: 18 of 19 pass. A long text opens at its offset in the first frame, and after another document it comes back at the same offset and caret. The one failure is the check's own: a field opens with its caret at the end, so End moved nothing. Fixed in 70ba76f33.
  - Unit tests: 'commits by another process are seen while it keeps the database open' gave up after 30 s. It is T806's test, landed today, and this branch does not touch that package. It passes three times of three on the Mac. The cause is not known.
  - A second run is started on 70ba76f33.
- 2026-12-23T15:45Z The trial with real input moved from the build machine's line to a hosted runner (gh-51372481330), as the coordinator asked. The one waiting in the line is stopped.
  - Main is merged into kit/t791-document-text for it (c2f1a4cc2). The ten pictures are the same as before, and Open Preview still needs no build.
- 2026-12-23T15:51Z The title and the text were tried with real keys and pointer, headless on Linux (gh-51373262033, at c2f1a4cc2). 25 checks pass and one fails.
  - Passing: New Note types in its title with no press, Return goes to the text, the focus stays in the list on going back, undo stays in its note, a long text scrolls under a still title at both sizes, and the line being typed stays in view, also after the save warning has come.
  - An earlier trial of the same day (gh-51372481330) does not count for the long note: its script was on an empty one.
  - Failing, and a real fault: a field opens with its caret at the end of its text, so the first focus scrolled a longer note to its end. The text now opens with its caret at the start. A fourth trial is started.
  - Seen: when the warning appears while the caret is at the end, the caret's line is out of sight until the next key.
  - Seen: a press in the empty space under a short text puts the caret in the last line at the pointer's place, not at the end. The renderer decides that, for every text area.
  - Seen: Tab leaves the text, as in a text area. It inserts nothing.
- 2026-12-23T15:54Z The trial with real input passes whole at 8db80e46e (gh-51374019874, 27 checks, headless on Linux). Not tried on macOS.
  - Return in the title of a long note goes to the start of its text, unscrolled, at both window sizes.
  - Still so, and not changed: a warning that appears hides the caret's line until the next key, a press under a short text goes to the last line, and Tab leaves the text.
  - A hosted job is a trial and not a check: the checks are written after the owner says the design is right.
- 2026-12-23T16:00Z Tab in the text, asked for by Apps with a way out by keyboard: Tab inserts a tab, Control-Tab leaves forwards, Control-Shift-Tab and Shift-Tab leave backwards. Proposed to Apps and the coordinator.
  - It waits for the insert at the caret (T873). Until then Tab leaves the text, as now.
  - The line hidden when a warning appears is T900.
- 2026-12-23T16:01Z Apps agrees to the keys for Tab in a document's text.
  - Their condition: inserting a tab, the way out by keyboard and its accessible description land together. Until then Tab goes on leaving the text.
- 2026-12-23T16:05Z The coordinator agrees to the keys for Tab. It is shown in the design round once it exists; what the owner is looking at now does not change.
- 2026-12-23T16:06Z The second step's run is green: 51371258587 on `kit/t791-caret` at 70ba76f33, every arm64 job and macOS. All 20 `field-caret` checks pass, in 8 s.
  - x86_64 was not run. The branch merges with main without a conflict; the merged tree has not been run.
  - The unit test that failed in the first run (T806's, of the live queries) passed here in 58 ms. Why it failed then is not known.
  - Ready for the coordinator to read. T873 builds on this head.
  - Not joined to the document's text yet: that follows the owner's answer on the design.
- 2026-12-23T16:07Z The coordinator lands the second step with T873 in the next joint tree, each as its own commit. x86_64 is run there. Nothing more is pushed to `kit/t791-caret`.
- 2026-12-23T16:35Z The coordinator has read the second step and accepted it for the next joint tree, with T873. Main is merged into the branch when they name the commit.
  - With an input method composing, the caret told and asked for is the place in the field's own text, where the composed text will be written. Read in the code, not run.
  - Found for T873 and sent to its agent: an insert by code drops what a person is composing, unless the composition is finished first.
- 2026-12-23T16:43Z Main (19cfc74ac) is merged into `kit/t791-caret`, now at 9ce552ef7. Five files met T779 and T668; the resolution agrees with the one on T873's branch.
  - A fault found in the merge and repaired: an offset to show did nothing in an area that scrolls sideways only, where T779 has made the start and the end work. A check is added, `scroll-into-view.offset`.
  - The protocol page now names the offset and the multi-line inputs where they were missing.
  - A hosted trial compiles it and runs the core's tests and the two parts: gh-51385016376.
- 2026-12-23T16:51Z The trial of the merged branch passed: gh-51385016376 at 9ce552ef7, Linux arm64. The native module compiles, the core's tests are green, `field-caret` passes 20 of 20 and `scroll-into-view` 10 of 10, the new case of an offset sideways included.
  - That new case was not seen to fail without its repair: the fault was read in the code.
  - The coordinator wants one head for this step and T873: T873's branch takes 9ce552ef7, and nothing more is pushed to `kit/t791-caret`. macOS, x86_64 and the other parts are for the joint tree's full run.
- 2026-12-23T16:53Z The second step goes into the coordinator's joint tree A, inside T873's head. T873's agent runs one more trial of their own insert before that tree's run starts.
- 2026-12-23T17:03Z The second step's final head for the joint tree is T873's b45fdbc0b, with main 829a6291c merged. I checked that this step is in it whole.
  - Their trial passed on the head before that last merge (gh-51387046233). The merge itself, macOS and x86_64 are for the joint tree's full run.
- 2026-12-23T17:22Z Tab in the text: the insert of T873 is not enough. Nothing in the framework moves the keyboard on as Tab does; the renderer's one call for it stops at the last stop, which in Notes is likely the text itself.
  - Proposed to the coordinator: a small renderer patch, a setting on a multi-line field. Tab inserts a tab, and Control-Tab goes where Tab would have gone. It needs a renderer version after the next one.
  - Nothing changes in what the owner is looking at.
- 2026-12-23T17:36Z Tab in the text of a document is written, on a branch of its own (kit/t791-tab, 586b53967). The branch the owner's preview opens is not touched.
  - Tab types a tab, as any character is typed. Control-Tab goes on to the next control, Shift-Tab and Shift-Control-Tab go back to the title.
  - A screen reader hears the way out after the text's name: "Press Control-Tab to leave the text." Elements can now carry such a description (aria-description).
  - The renderer moves the focus itself, by the order Tab has. That needs a small change in it, proposed as a patch, off by default: the branch waits for a renderer version that carries it.
  - Our fields have no read-only form, so Tab in a read-only field is tried with a small program of the trial's own, not by a check that stays.
  - A first trial builds the renderer with the patch and runs the new check, document-tab. No result yet.
- 2026-12-23T17:46Z The first trial of Tab in a document's text (gh-51396141683, Linux arm64, 586b53967, renderer pin-2026-12-23d with the patch) is read.
  - A program against the patched renderer: 19 of 19 cases. Among them: Tab in a read-only field moves the focus; alone in its window, Control-Tab stays and writes nothing, and after Escape Tab comes back; two carets; a rich list; a one-line and a secure field; a field that does not ask is as before.
  - The check document-tab: 10 of 11. field-caret and the core tests pass.
  - The one that failed judged nothing: its app was started without what the frame recorder needs, so no frame was recorded. It would also have passed without the change, since it pressed an arrow first, which shows the ring by itself. Both are corrected (the ring is now judged straight after a press).
  - The branch is on the new renderer version now (kit/joint-k2, f17fb003). The patch applies to it.
  - The second trial builds that, then breaks the change in two ways on purpose, where the check must fail.
- 2026-12-23T17:58Z The second trial (gh-51398344909, Linux arm64, 9952d5fe1, renderer f17fb003 with the patch) is read.
  - document-tab passes 11 of 11, and the program 19 of 19.
  - With the field no longer asking for Tab, eight of the eleven fail, as they must.
  - With my line that turns the focus ring on taken out, all still pass: the renderer's own Tab move already shows the ring. The line is gone from the patch (149faaf70), which is smaller for it.
  - A third trial builds the final patch, then takes the ring out of that move, to see that the ring's check can fail.
- 2026-12-23T18:02Z The second step's part in the framework is on main (171946f81): a field tells where its caret and its scrolling are, and takes both back when it is built. DocumentText does not pass them on yet: that joins once the owner has answered on the look.
- 2026-12-23T18:10Z Tab in the text of a document is done in its branch and waits for a renderer version that carries its patch: kit/t791-tab, 6fcedcd89.
  - The third trial (gh-51400670493, Linux arm64, 149faaf70, renderer f17fb003 with the final patch): document-tab 11 of 11 in 8 s, the program 19 of 19.
  - With the ring taken out of the renderer's Tab move, the ring's check fails and no other does. So both ways of breaking the change are seen.
  - Not tried: macOS (whether the system hands Control-Tab to the window) and x86_64. On macOS nobody is stuck meanwhile: Shift-Tab goes back, and Escape then Tab leaves the text.
  - The owner sees it in the round once their preview can be built with it. The preview's branch is unchanged.
- 2026-12-23T18:17Z A check for macOS is written (54511b259): os.mac.document-tab asks whether a window hears Control-Tab, or the system keeps it.
  - It posts real keys. It fails with "the system keeps Control-Tab" if the text hears Control with another key and not with Tab. It is UNJUDGED, with why, where no press or key arrives.
  - Its verdicts were tried against a stand-in for the app, nine cases. The script itself and the new command of the input helper have never run on a Mac: nothing is compiled on the owner's.
  - The coordinator puts its step into the workflow with the renderer version that carries the patch.
- 2026-12-23T18:43Z Tab's macOS check: a trial branch on tree D's base, `kit/d-tab-trial` at 26b2bcd46.
  - It is for one run of the check and does not land: it holds the title and the text whose look waits for the owner.
  - The base already has `aria-description` (T544), so that part of my change is gone. What is left is `insertsTab`, its two checks and the held key of the input helper.
  - The input helper's new mouse commands (T548) and `heldkey` stand side by side.
  - Type check and the style rules pass. A hosted Linux job is running: gh-51409958495. Nothing has run on a Mac yet.
- 2026-12-23T18:53Z Tab on tree D's base: the hosted Linux job is green, gh-51409958495 (arm64, the renderer as pinned).
  - `document-tab`, `field-caret`, `text-foot` and the core tests pass at 26b2bcd46.
  - Not tried: x86_64, and the check on macOS. The head and the workflow step for it are with the coordinator.
- 2026-12-23T19:24Z Tab on macOS, from the trial run 51412095684, and the change it asked for (e4428d95a on `kit/d-tab-trial`, still not for landing).
  - On a Mac Tab types a tab, Shift-Tab goes back, and Escape, then Tab, leaves the text. Control-Tab does not reach the text.
  - So the description there now says "Press Escape, then Tab, to leave the text." On Linux it still says Control-Tab. The macOS check judges that sentence and that way out, and no longer asks about Control-Tab.
  - A correction: the check said "the system keeps Control-Tab". That was my guess at the reason. AppKit gives the key to a view that asks for it, and the renderer asks only with a feature for private Apple interfaces, which our build leaves off.
  - Checked: types, style rules, and the check's verdicts against a stand-in. The new sentence has not run on a Mac.
  - For the time after the owner's answer, from the same run's pictures: the field "Note text" draws below its box in two entries, and in dark the label of "New Note" is 0.84 pt off the middle in five.
- 2026-12-26T08:37Z The owner answered the design round. Settled, in the owner's words (2026-12-26T08:34Z, this task's thread):
  - "Title 24 is good."
  - "Text 14 with our standard (macOS) line height is good."
  - "Let's make sure to have robust auto-lists on dash and on numbers. It's frustrating when these don't work well. Also a button to start a task list."
  - "Also, new note can just be an icon. We'll need a search bar."
  - On the save warning: "The design of the app will be local first. It's saved locally, with some CRDT sync behind the scenes, so \"failed to save\": isn't really a failure mode."
  - And in T496's thread (2026-12-26T08:25Z): "For the content of a note itself, I don't want multiple field, just one big editor panel: where we can write directly in it. The title will be the first paragraph."
- 2026-12-26T08:37Z So the two fields of the first version (a title and a text) become one editor. Its first paragraph is the title, at 24; the rest is at 14.
  - Read in the renderer's source, not tried: its editor already holds a kind for each line (heading, bullet, number), goes on with a list on Return, ends it on a second Return, nests with Tab and renumbers.
  - Missing there: a list that starts when a dash or a number is typed, a task list, and a heading of exactly 24 (its largest is 1.5 times the text, 21).
  - Not answered yet: whether the caret alone may show the focus.

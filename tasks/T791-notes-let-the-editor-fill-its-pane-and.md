---
id: T791
title: Notes — Let the editor fill its pane and return to the saved caret
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T15:19Z
waiting: the owner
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

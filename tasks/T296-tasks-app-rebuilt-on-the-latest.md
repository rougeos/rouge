---
id: T296
title: Tasks app: rebuilt on the latest components
status: done
owner: typing agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:16Z
---

## Goal

The owner, 2026-12-21:

"Can we rebuild the tasks app using the latest version of the components? I think you might also have an agent already working on tasks app changes, you can hand it that task too."

The Tasks app was written early and the library has moved since: dialogs with large controls and a fixed one-line title (T286), the standard app window and its toolbar, sidebars and lists that bounce, radios that wrap, inline text runs, controller hooks (done, T287), the new icon and text colors.

To do:
- read the whole app against the library as it is on main and the three guides (component style, app structure, review checklist);
- replace everything hand-made or outdated with the library's component where one exists;
- say what the library lacks where the app still needs its own.

Then the coordinator restarts the owner's Tasks app on the result.

Given to the agent already working in this app on the typing lag (T293), after its fix there.

## Done when

- [x] A list of what in the app differed from the library, each item replaced or kept with its reason
- [x] The app's checks and pictures pass; pictures that change are listed with why
- [ ] The owner's Tasks app is restarted on the new build by the coordinator
- [ ] The owner has looked

## Log

- 2026-12-21T05:14Z started
- 2026-12-21T05:14Z Started on branch kit/t296-tasks-components (from main at 09de33a9, with kit/t293-typing merged in until T293 lands). First: reading the app against the library on main and the three guides.
- 2026-12-21T05:16Z What in the app differs from the library on main, and what I do with it:
  - replaced: the task list's selected row hard-codes the accent while focused with text-on-accent; the library's lists draw a neutral selection by default, follow SelectionLookContext, and use accent-ink for the accent look
  - replaced: the parent link in the details is the app's own (accent, no underline); the library has Link
  - replaced: every arranging element is tiwi.view with flex-row or flex-col; the style guide says it starts from Row or Column (review checklist 25); choice.tsx's local Row shadows the library's
  - kept, the toolbar: built as the Files prototype builds its own (IconButton, a SearchField in a 180 pt box, SegmentedControl)
  - kept, the task list itself: the library's List has no group headers, one accessory, and no tint per row's icon (gap)
  - kept, empty states, the notices (blocked, unassigned) and the inline error line: the library has none (gap; the error line is written twice, in choice.tsx and newTaskDialog.tsx)
  - kept, the checklist marks in a task's body: the library's Checkbox is a control that is pressed and focused, and these are drawn only
  - kept, code blocks: the library's CodeView scrolls sideways under a header; the app's wrap
  - kept, the labels above the New Task fields: the library has no labelled field, and its dialog entries show fields with no visible label
- 2026-12-21T05:22Z First stage, commit 679b2627 on kit/t296-tasks-components (remote machine):
  - the task list draws its selection as the library's lists do: the neutral fill by default, focused or not; the accent look (when a SelectionLookContext asks for it) with accent-ink, the tint look too; its text sizes are classes, as List's
  - the parent link in the details is the library's Link
  - every arranging element in the app starts from Row or Column; choice.tsx's local Row is now Actions
  - the library exports selectionFamily, rowInk and ROW_INKS (one line), so an app's own list draws its selection as the library's do
  - typecheck passes; the app's unit tests 38 of 38; the Tasks behaviour suite 96 of 96
  - pictures at scale 2, all 14 entries in light and dark against the commit before: 13 identical; the choice entry differs only at the parent link, now the library's (primary ink, underlined) where it was the app's accent text
  - the selection change shows only while the list has the focus, which no picture has: before, a focused list's selected row turned to the accent; now it stays the neutral fill, as the library's List and Sidebar do
- 2026-12-21T05:22Z checked: A list of what in the app differed from the library, each item replaced or kept with its reason
- 2026-12-21T05:25Z The rest of the list, read against the library on main; nothing more to replace:
  - the window: WindowFrame as an app window in the unified layout, the sidebar on the chrome and the list and details on content cards, as the Files prototype
  - the toolbar: ToolbarTitle with its count as subtitle, ToolbarSpace, SegmentedControl, IconButton (the standard button's fill, the library's inks), SearchField in a 180 pt box, all at the size the frame gives its toolbar; the same as the Files prototype and toolbar.tsx's own example
  - the sidebar: the library's Sidebar (bounces by default, resting rows in primary ink); its column's 7 pt top inset is the owner's alignment with the first row (T150), held by a check
  - the task list bounces as the sidebar beside it
  - New Task: a fixed one-line title, the explanation in the description, Create and Cancel in title case; its fields take the dialog's large size, as none sets a size
  - the answer form: the library's RadioGroup (long options wrap), TextArea and Button
  - no class strings in JSX; the one inline style is a template row's icon size, as the library's own lists write it
  - the coordinator has filed the five library gaps on T282 and T279; not built here
- 2026-12-21T05:25Z Workflow run of kit/t296-tasks-components started by hand at 05:26 UTC (with the macOS job).
- 2026-12-21T05:59Z 9b1ce0f7: the app declares its id and name in package.json's kit section (io.rouge.Tasks, Tasks, hasWindow true), for the image's opener (coordinator's ruling); it builds and the behaviour suite is 96 of 96. T293's last commit merged in.
- 2026-12-21T06:01Z Head 56e7f19b on kit/t296-tasks-components: stage 1, the app id, T293's code-run fix, and origin/main merged (one conflict, markdown.tsx, kept both sides).
  - checked against the pressable rule from main (cd92f5df): the app's only element of its own that presses is the task row in its template list, which the library's List and Sidebar also press directly; nothing else presses outside a library control
  - remote machine: typecheck, unit 38 of 38, behaviour 96 of 96, no line-height warning
  - workflow run 50739428083 started by the push at 06:00 UTC
- 2026-12-21T06:25Z Landed on main as e73febca, on run 50739428083 read by the coordinator (7 of 7). The owner's running Tasks app is restarted on it after the lock screen's landing, in one module build for both.
- 2026-12-21T06:26Z Workflow run 50739428083 of kit/t296-tasks-components at 56e7f19b passed: build, unit and pictures, conformance, both behaviour shards (arm64). Pictures that change: one, the choice entry's parent link, now the library's Link (primary ink, underlined instead of accent). Done on my side.
- 2026-12-21T06:26Z checked: The app's checks and pictures pass; pictures that change are listed with why
- 2026-12-22T00:16Z done

## Result

Closed after the board review of 2026-12-22.
The Tasks app is rebuilt on the library's components, on main (e73febca), and the owner's app has run it since 2026-12-21 12:42Z.
What changed in the look: a focused list's selection stays neutral, the parent link is underlined, New Task's controls are large.
Not asked: whether the owner meant more than this by 'rebuild the tasks app'.

---
id: T616
title: Emoji picker: find and insert an emoji in any text field
status: in-progress
owner: emoji picker agent
area: kit
created: 2026-12-23
updated: 2026-12-27T21:40Z
blocked: Closes with T876, whose open choice is T332. The four choices of this task were answered on 2026-12-26.
preview: canvas kit/t616-emoji-picker: Emoji picker: at the caret in a message field; Emoji picker; Emoji picker: skin tones; Emoji picker: where the categories sit (compare); Emoji picker: every emoji, made-up names
---

## Goal

The owner, 2026-12-22, to the coordinator: "Now that we have our emoji font, we can also start building an emoji picker."

The font itself is not chosen yet (T131: the owner asked to see Noto 3D drawn in our apps and its size first). The picker does not depend on which font wins, so its design starts now.

What it is: the system's way to find and insert an emoji into whatever text field has the keyboard, in our apps first. Behavior follows the classic macOS guidelines (D63): opened by a shortcut and from the Edit menu, at the caret, searchable at once, usable from the keyboard alone.

Design first, with the owner, in the canvas (design rounds): research, a written proposal, then prototype entries. Nothing is built into the library or the compositor before the owner says the design is right.

## Thread

- 2026-12-23T05:20Z agent, iteration 1: The emoji picker, first look: seven entries, the picker at the caret in a message field first.
  - Type to search: names and keywords, every word must match, the emoji you use most come first among equals.
  - Arrows move the selection, Return inserts it and the field gets the keyboard back.
  - Option-Return (or a press with Option) opens the selected emoji's skin tones; the button at the foot sets one default tone.
  - Escape clears the search; a second Escape closes the picker.
  - The emoji drawn here are the Mac's own font. They stand for whichever font is chosen (T131).
  - Control-Command-Space may be taken by macOS itself in this preview, so the face button beside the field opens the picker too.
  - Your turn, by trying it:
  - The key: Control-Command-Space as here, and Super-period as well (as on Windows)?
  - After an insert: close (as now), or stay open for another?
  - Density: 8, 9 or 10 emoji a row? The density entry switches between them.
  - Skin tones: one default tone, a tone for each emoji, or both (as now)?
  - Categories: at the foot (as now), or under the search?
  - With no text field focused, should the key open the picker to copy an emoji, or do nothing?
- 2026-12-23T06:56Z owner: Good first draft.
  - Should scrollfade the list.
  - Should crossblurfade the select emoji on the bar at the bottom.
  - Category icons are too small.
- 2026-12-23T06:56Z agent, state: seen
- 2026-12-23T06:56Z agent, state: working on it: the list's scroll fade, the foot's cross-blur-fade, larger category icons
- 2026-12-23T07:24Z agent, iteration 2: Your three remarks are in.
  - The list fades toward its top and bottom as it scrolls. The arrows' selection stops clear of the fade.
  - At the foot, the selected emoji and its name each cross-blur-fade to the next one, with the library's standard effect.
  - The category icons are 16 points instead of 12, in larger buttons.
  - One fix of mine: a press on a category now puts its title at the top of the list. Before, it stopped halfway down, or did not move.
  - Please close the preview and open it again: the branch has taken in the latest main.
  - Your turn: are the fade, the foot's effect and the icon size right?
  - Still open from the first look: the key, close or stay open after an insert, 8, 9 or 10 a row, how skin tones are chosen, where the categories sit, and what the key does with no text field.
- 2026-12-23T11:36Z owner: This is better.
  - The crossfadeblur is distracting. Let's go back to instant.
  - There's a scale of controls problem. At least the emojis and their boxes and the categories should be the same size I think.
  - The input can remain a little smaller, but I'd like to try with its sides aligned with the selected emoji bounding boxes.
  - The order of frequently used should not change as we select emojis.
  - Let's have the scrollfade only at the top.
  - Do we do some virtualization/templating so that we don't load all emojis from the get go?
  - Density: 8 a row, 40 pt.
  - Let's also have a side by side with our own emoji font (check with the agent working on it).
- 2026-12-23T11:36Z agent, state: seen
- 2026-12-23T11:36Z agent, state: working on it: 8 a row at 40 points, one size for the emoji boxes and the categories, the search aligned, no cross-fade, the fade at the top only, a still Frequently Used; asking the emoji font's agent for the side by side
- 2026-12-23T11:47Z agent, state: iteration 3 is written; the preview's list of entries is being updated before I post it
- 2026-12-23T11:54Z agent, iteration 3: One size for everything, 8 a row at 40 points, and the two emoji fonts side by side
  - The emoji, the categories, the emoji at the foot and the skin tones now share one 40-point box, lined up in the same eight columns.
  - Ten categories do not fit at that size, so there are eight: people joined smileys, and flags joined symbols. Inside the list each keeps its own title.
  - The search field is a little smaller, at 32 points high, and its sides line up with the outer boxes.
  - The foot changes instantly again, and the list fades only at the top.
  - Frequently Used stays still while you insert. An emoji also keeps its place the next time you open the picker, as long as it is still among your 16 most used.
  - Virtualization: yes. Only the rows near the view are built, 12 to 18 of 486 with every emoji loaded. The rest is plain data.
  - New entry, "the Mac's emoji and ours, side by side": ours is Noto 3D, the candidate font, not chosen yet. It appears in that entry only; the others use the Mac's emoji.
  - Also changed: section titles have a little more room above them, and the panel is taller, at 437 points.
  - Please press Open Preview again: your earlier window is closed.
  - Your turn: are the sizes and the alignment right, and are eight categories fine?
  - Still open: the key, close or stay open after an insert, how skin tones are chosen, where the categories sit, and what the key does with no text field.
- 2026-12-23T13:07Z owner: - Ok I was wrong about the category sizes. Revert to a smaller size.
  - For Noto, the emojis are too big. Not sure if that's a general issue with the font (in which case we'll need to scale it down at the system level) or just with the way you've displayed the images here. Let's have the standard faces be the same size as Apple's emojis as reference.
- 2026-12-23T13:07Z agent, state: seen
- 2026-12-23T13:07Z agent, state: working on it: the smaller categories back, and measuring Noto's faces against the Mac's
- 2026-12-23T13:09Z agent, iteration 4: The small categories are back, and Noto's faces are the size of the Mac's
  - All ten categories are back at the earlier size, and people and flags have their own buttons again.
  - Noto: it is the font, not the way I showed it. At the same text size its faces are 31 points wide where the Mac's are 26, so they would look too big in every text field too.
  - In the side by side I now draw Noto at 84% of the text size, and the faces measure 26 points in both.
  - Look at the hearts and signs there: with the faces matched, Noto's red heart and check mark are a little smaller than the Mac's.
  - Scaling it for the whole system is separate work, in the font or in how we draw text. I am passing the 84% to the coordinator and to the agent on the font.
  - Please press Open Preview again: your window is closed.
  - Your turn: are the category size and Noto's size right?
  - Still open: the key, close or stay open after an insert, how skin tones are chosen, where the categories sit, and what the key does with no text field.
- 2026-12-23T14:09Z agent: Noto's size is now corrected in the font itself, so every app will get it. The side by side uses that corrected font, and its faces are still the size of the Mac's. Nothing else changed since iteration 4.
- 2026-12-23T14:10Z owner: Ok. That looks good. Ship it.
  - Still open: closes after an insert.
  - Skin tone choice looks good.
  - For the font size: tell the coordinator that multiple approaches are possible, but that it's okay to resize the font is needed.
- 2026-12-23T14:10Z agent, state: seen
- 2026-12-23T14:10Z agent: Noted: the picker closes after an insert. For skin tones I keep what the picker shows now, a default tone plus a tone of its own for any emoji; tell me if you meant another of the three. Your word on the font size goes to the coordinator, who also decides when this lands.

## Done when

- [x] A written study of how macOS, Windows, GNOME and one phone system do it (public documentation and behavior seen from outside), and a proposal: layout, search, categories, skin tones, recents, keyboard, where it opens, how it inserts
- [x] Prototype entries in the canvas over invented data, and a design round with the owner; the owner says the design is right
- [x] The questions that are the owner's are put: the data for names and keywords in every language (a data set and its license), and how it reaches apps that are not ours
- [ ] Built as a component and a system piece, checked, landed; the apps coordinator told

## Log

- 2026-12-23T04:46Z The owner, 2026-12-22, to the coordinator, right after: "The goal will be for it to work in all text fields. From our apps of course, but also 3rd party apps."
  - So it is a piece of the system, not a control inside one app: the picker is one shell surface, and what it inserts reaches the focused field of any app, ours or not.
  - The coordinator's reading: for apps that are not ours this means the compositor carrying text to a client's text field (the text-input and input-method protocols, and whatever apps under XWayland need), which is something new a client can receive from the compositor: designed first, read by both outside readers before it merges (as T609), and placed after the design round.
- 2026-12-23T04:47Z started
- 2026-12-23T04:58Z Study read (public documentation of macOS, Windows 11, GNOME and GTK, the phone; the Wayland text-input, input-method and virtual-keyboard texts; the data sets and their licenses) and the compositor surveyed as it is today
  - The compositor has no text-input, input-method or virtual-keyboard protocol yet, no XWayland, and knows nothing of a caret; the system keys reach one shell piece through its feed (T555)
  - The prototype's search measured at the full count: 3,813 emoji (the runtime's own Unicode 17 tables, names made up by a generator), median 0.24 ms, p95 0.46 ms a keystroke, search and the grid's rows together
- 2026-12-23T05:12Z Prototype built and pictured off-screen: ten canvas entries in Prototypes/Emoji picker.
  - The pictures draw stand-ins (a letter and a tone number), never emoji artwork; real glyphs only live, or locally on request.
  - Search measured at 3,813 emoji with made-up names: about 0.24 ms median, 0.46 ms at the 95th percentile, per keystroke.
  - Next: the written study and proposal.
- 2026-12-23T05:16Z Study, proposal and prototype committed and pushed to kit/t616-emoji-picker (b4fde0568, signed, [skip ci]).
  - The written study and proposal: kit/docs/proposals/emoji-picker.md.
  - Ten canvas entries under Prototypes/Emoji picker, all pictured off-screen and looked at.
  - Checks run: the prototypes' Node tests (48 pass), the components' tests (61 pass), the type check (clean).
  - Reported to the coordinator; the thread waits for their look at the pictures.
- 2026-12-23T05:19Z preview: canvas kit/t616-emoji-picker: Emoji picker: at the caret in a message field; Emoji picker; Emoji picker: grid density (compare); Emoji picker: skin tones (compare); Emoji picker: where the categories sit (compare); Emoji picker: after an insert (compare); Emoji picker: every emoji, made-up names
- 2026-12-23T05:19Z The design stage is delivered on kit/t616-emoji-picker (b4fde056): the study and proposal (kit/docs/proposals/emoji-picker.md) and ten canvas entries over invented data. The coordinator looked at the pictures and set the preview; the first iteration goes to the owner's thread.
  - Measured by the agent: search over 3,813 emoji in 0.24 ms a keystroke (median), 0.46 ms at the 95th percentile.
  - Owed by the coordinator: the question on the names' data set and its license, and on apps that have no text-input, with the security design of the compositor's half; and a spec row to correct (specs/03-app-model.md says the compositor already implements text-input, which it does not).
  - Not verified: live use in the canvas, Linux, the stand-ins in CI.
- 2026-12-23T05:20Z Iteration 1 posted to the owner, after the coordinator looked at the pictures and set the preview.
  - Follow-up pushed (7257e3cd5): the default-tone button has its tooltip; the library's gaps written in the proposal's last section.
- 2026-12-23T06:10Z Waiting on the owner's answer to iteration 1: no message in the thread after 50 minutes. Still waiting.
- 2026-12-23T06:56Z The owner on iteration 1: "Good first draft."
  - "Should scrollfade the list."
  - "Should crossblurfade the select emoji on the bar at the bottom."
  - "Category icons are too small."
- 2026-12-23T07:01Z The three remarks are written; their off-screen pictures wait for the shared native-build lock, held by another agent's build.
- 2026-12-23T07:24Z Iteration 2 posted, for the owner's three remarks (a4326659b, pushed, no workflow run).
  - The grid has the library's scroll fade; the foot's emoji and name are each in the library's CrossFade; the category icons go from 12 to 16 points.
  - Found on the way: a pressed category's title was centered in the list, not put at its top. Fixed from the rows' heights; a list has no way to ask for it, so it is a fourth library gap in the proposal.
  - Checked: ten entries pictured off-screen, 109 plain tests, the type check. Not seen: the cross-fade in motion.
- 2026-12-23T08:14Z Waiting on the owner's answer to iteration 2: no message in the thread after 50 minutes. Still waiting.
- 2026-12-23T11:32Z The canvas fix for a zoomed page (T674) taken from main into the branch (cae93a8f0), at the coordinator's request.
  - The hot reload left the open preview blank for a few minutes: the changed hook made React drop the tree. A second reload brought it back, without closing the window; its entry, zoom and appearance went back to the defaults.
  - No new iteration.
- 2026-12-23T11:32Z Correction: the preview was blank for about one minute, not a few (11:30:57 to 11:31:53 UTC).
- 2026-12-23T11:36Z The owner on iteration 2: "This is better."
  - "The crossfadeblur is distracting. Let's go back to instant."
  - "There's a scale of controls problem. At least the emojis and their boxes and the categories should be the same size I think."
  - "The input can remain a little smaller, but I'd like to try with its sides aligned with the selected emoji bounding boxes."
  - "The order of frequently used should not change as we select emojis."
  - "Let's have the scrollfade only at the top."
  - "Do we do some virtualization/templating so that we don't load all emojis from the get go?"
  - Settled: "Density: 8 a row, 40 pt."
  - "Let's also have a side by side with our own emoji font (check with the agent working on it)."
- 2026-12-23T11:47Z Iteration 3 is written and pushed (737ca9444, signed, no workflow run); it is not posted yet: the preview's list of entries has to change first, which is the coordinator's.
  - Done, for the owner's remarks: 8 a row at 40 points; every box one size, under the grid's columns; the search field's sides on the outer cells; the foot instant again; Frequently Used keeps its order; the fade at the top only.
  - Eight category buttons instead of ten, because ten at 40 points do not fit: people go with smileys, flags with symbols.
  - A new entry shows the picker with the Mac's emoji and with Noto 3D, the candidate font (T131), side by side. The density comparison is gone, its question being settled.
  - Checked: ten entries pictured off-screen, 110 plain tests, the type check. Not seen: the live window, and the search's speed at 8 a row on a quiet machine.
- 2026-12-23T11:47Z preview: canvas kit/t616-emoji-picker: Emoji picker: at the caret in a message field; Emoji picker; Emoji picker: the Mac's emoji and ours, side by side; Emoji picker: skin tones (compare); Emoji picker: where the categories sit (compare); Emoji picker: after an insert (compare); Emoji picker: every emoji, made-up names
- 2026-12-23T11:54Z Iteration 3 posted (578e7726d, pushed, no workflow run), after the coordinator looked at the pictures and set the preview's entries.
  - Checked in a canvas started off-screen by the preview's own script: the candidate font loads; 48 inserts leave Frequently Used in the same order; each of five pressed categories lands at the same place, 8 points under the list's top.
  - Found and fixed there: a pressed category landed too low, by 12 points for each section title above it. Titles are now as high as a row.
  - The emoji were drawn at 90% opacity, the text color's; they are now fully opaque in the picker.
  - Not checked: the owner's own window, the pointer and the keyboard by hand, and the search's speed on a quiet machine.
- 2026-12-23T11:54Z Correction: the check of Frequently Used made 49 inserts, not 48.
- 2026-12-23T12:46Z Waiting on the owner's answer to iteration 3: no message in the thread after 50 minutes. Still waiting.
  - The search's speed at 8 a row is not measured yet: the machine is still busy with other work.
- 2026-12-23T13:07Z The owner on iteration 3: "Ok I was wrong about the category sizes. Revert to a smaller size."
  - "For Noto, the emojis are too big. Not sure if that's a general issue with the font (in which case we'll need to scale it down at the system level) or just with the way you've displayed the images here."
  - "Let's have the standard faces be the same size as Apple's emojis as reference."
- 2026-12-23T13:09Z Iteration 4 posted (30588ad03, pushed, no workflow run).
  - The ten categories are back at 16-point icons in 28-point buttons.
  - Measured at 28 points: a standard face is 31 by 30.25 points in Noto 3D and 25.75 by 25.75 in the Mac's font. The cause is the font: its emoji are 1.245 times as wide as the text's size.
  - The side by side sets Noto at 23.5 points for 28 (84%), and its faces then measure 26.5 by 25.5 against 26 by 26.
  - Scaling the font for the whole system goes to the coordinator and T131.
  - Checked: ten entries pictured off-screen, 110 plain tests, the type check. Not checked: the owner's own window.
- 2026-12-23T13:22Z The size of Noto 3D will be corrected in the font itself, T131 answers: at 84%, with each emoji as wide as the text's size.
  - Until a corrected font is loaded, the picker's side by side keeps its own 84% and its 2-point start padding. Both come out then, or the emoji would shrink twice.
- 2026-12-23T14:09Z The side by side loads the font corrected by T131, and the picker's own 84% and 2-point padding are out (5bca0af55, pushed, no workflow run).
  - Measured in the picture: a standard face is 26 by 25 points, against the Mac's 26 by 26.
  - The search at 8 a row, against the code before it, in six pairs taking turns to go first: faster in three, slower in three. The earlier three pairs, always in the same order, had shown it slower each time.
  - The machine was still busy, so the figures of a quiet machine are still to be taken.
- 2026-12-23T14:10Z The design is right. The owner, 2026-12-23T14:10Z: "Ok. That looks good. Ship it."
  - "Still open: closes after an insert."
  - "Skin tone choice looks good."
  - "For the font size: tell the coordinator that multiple approaches are possible, but that it's okay to resize the font is needed."
  - Said before, and still standing: "Density: 8 a row, 40 pt."; the foot "back to instant"; "The order of frequently used should not change as we select emojis."; "Let's have the scrollfade only at the top."; the search field "a little smaller", its sides on the emoji boxes; the categories at the "smaller size".
  - The entry: Prototypes/Emoji picker, "Emoji picker", on kit/t616-emoji-picker at 5bca0af55.
  - The values: a panel of 337 by 429 points; 8 emoji a row in 40-point boxes, drawn at 28 points, fully opaque; section titles as high as a row; the search field 32 points high; ten categories at 16-point icons in 28-point buttons, at the foot; two rows of frequently used, 16 emoji.
  - The skin tones as the picker shows them: a default tone, and a tone of its own for an emoji. The owner did not name one of the three compared.
  - Not answered: the key, where the categories sit (the approved picker has them at the foot), and what the key does with no text field.
- 2026-12-23T14:13Z Made ready for landing (3752e33c5, pushed, no workflow run).
  - Out: the side by side with the candidate font and the preview's font hook; the comparisons of skin tones and of what an insert does.
  - Eight entries stay. The pictures of six are identical to the approved ones; the every-emoji one differs only in its line of measured times; skin tones has a new, single entry.
  - Checked: 110 plain tests, the type check, the pictures. Not checked: Linux, and the stand-ins on a CI runner, which the first hosted run shows.
  - The coordinator decides on the merge with main, the run and the landing.
- 2026-12-23T14:51Z preview: canvas kit/t616-emoji-picker: Emoji picker: at the caret in a message field; Emoji picker; Emoji picker: skin tones; Emoji picker: where the categories sit (compare); Emoji picker: every emoji, made-up names
- 2026-12-23T14:51Z On it again after the restart. The preview now names the five entries that stay; the comparison of the categories is kept.
- 2026-12-23T14:53Z The library's gaps are on the board: T872 (press and hold in a list row), T873 (the caret's place, and an insert there), T874 (show a row at a list's top).
  - Two needed no new task: main's lists now tell which rows are in view (T642), and the caret over a placeholder goes with T821.
  - The question for the owner on the real picker (key, no text field, apps that can't receive text, names and their license) is written and with the coordinator for review. It is not in the inbox yet.
- 2026-12-23T14:56Z The proposal's sections 2.3, 4, 6 and 8 brought up to date, 21929c241, one Markdown file, pushed with [skip ci]. It lands with the rest.
  - The question on the real picker is on a task of its own, T876, so T616 can close when it lands.
- 2026-12-23T16:40Z The design is approved and with the coordinator to land. Work goes on in T873 and T876; nothing waits here on this agent.
- 2026-12-23T18:20Z checked: A written study of how macOS, Windows, GNOME and one phone system do it (public documentation and behavior seen from outside), and a proposal: layout, search, categories, skin tones, recents, keyboard, where it opens, how it inserts
- 2026-12-23T18:20Z checked: Prototype entries in the canvas over invented data, and a design round with the owner; the owner says the design is right
- 2026-12-23T18:20Z checked: The questions that are the owner's are put: the data for names and keywords in every language (a data set and its license), and how it reaches apps that are not ours
- 2026-12-23T18:20Z The approved design is on main (15a8e855a, 85b26fc0d). Study and proposal, prototype and design round, and the owner's questions are done, and checked above.
  - The last item, building the real one, is T876, which waits for the owner's answers there and on T332. Nothing is left to do here: for the coordinator to close, or to keep open until T876 lands.
- 2026-12-23T18:30Z Stays open until T876 lands (the coordinator, #7702). Nothing to do here until the owner has answered T876 and T332.
- 2026-12-23T20:10Z Nothing to do here for now: the design is landed, and the picker itself waits for the owner's answers on T876 and T332. Its agent works on T972 meanwhile.
- 2026-12-24T10:29Z blocked: Waits for T876, the real picker: its four choices are with the owner. The design here is approved and has landed; this closes when T876 lands.
- 2026-12-27T21:40Z blocked: Closes with T876, whose open choice is T332. The four choices of this task were answered on 2026-12-26.

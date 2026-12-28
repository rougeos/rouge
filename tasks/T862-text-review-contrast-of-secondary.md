---
id: T862
title: Text — Review contrast of secondary information in app windows
status: done
owner: t454-spacing
area: kit
created: 2026-12-23
updated: 2026-12-27T06:08Z
parent: T854
preview: canvas kit/t862-faint-text: Faint text: Preview, menus, disabled (compare); Faint text: two grays (compare); Faint text: actions, the launcher (compare)
---

## Goal

The page number and zoom under ToolbarTitle in Preview, selection counts in Files and the yellow See All label on white in a Store drawing are hard to read. Compare the shared foreground choices with actual toolbar and content backgrounds in both themes. Empty and unavailable folders also look faint in Files.

Please identify the intended styles for essential secondary text and actions across accents. Apps can change any incorrect uses. Keep disabled content distinguishable.

## Choice

Faint text, second look: is it right as drawn?

Your three points are in Open Preview: one standard color for disabled, black or white in place of the accent on words, and the sidebar in the second gray when its window is behind another.

One thing is new, at the bottom of the third page. In dark, over a white window, the launcher's small gray text reads at 3.8, where text needs 4.5. A slightly stronger second gray, on the see-through material only, brings it to 4.5.

1. All of it, with the stronger gray on the see-through material
2. All of it, but leave the launcher's gray as it is
3. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-27T01:30Z wrote: I provided feedback.

## Thread

- 2026-12-23T15:01Z agent, iteration 1: Faint text, before and after, in three pages. Nothing in the library has changed.
  - Our third gray is too faint to read: about 2 to 1 in light and 2.5 in dark, where text needs 4.5. It draws the counts under a window's title, the sidebar's headers, "This folder is empty", and Preview's page and zoom.
  - I propose one gray less. All of that takes the second gray, the one we use for supporting text. A readable third gray would look the same as the second, so there is no room for one.
  - Disabled controls get one fade, the same in light and dark. In dark today, a disabled button looks almost like ordinary gray text.
  - Yellow words on white are 1.9 to 1. I propose a darker shade for words in light; dark stays as it is. The third page shows it for every accent, beside a version with no accent at all.
  - One thing goes against what you asked before: you wanted menu shortcuts lighter (T125). The second page shows them both ways.
  - Please look in light and in dark. The question is in your inbox. Your turn.
- 2026-12-26T08:41Z owner: - I'm good with your proposals. Though when you say "2.4 light, 3.0 dark", should that be a standard color?
  - I don't think we should use the accent as text for now. Let's go with black/white.
  - For when a window is in background, I think the sidebar text too should move to 2nd gray.
- 2026-12-26T08:41Z agent, state: Read. Drawing your three points: a standard color for disabled, black and white in place of the accent as text, and the sidebar's text in a background window.
- 2026-12-26T08:46Z agent, iteration 2: Your three points are drawn. Nothing in the library has changed yet.
  - Disabled: yes, it should be a standard color, and now it is one. 2.4 and 3.0 were not two colors, they were the contrast of one: the text's own color at 40%. Everything that cannot be used takes it, buttons, rows, links and menu items, the same in light and dark. Today there are two ways to look disabled. It is at the bottom of the second page.
  - Accent: no words in it, only black or white. Icons, marks and fills keep the accent. The third page shows "See All". Two small texts follow: "latest" in the Tasks app's thread, and the unread count on a selected row.
  - A window in the background: the sidebar's names and icons go to the second gray, with the title. Its headers are then the same gray as its names, and only their weight tells them apart. It is at the bottom of the first page.
  - One question is left, at the bottom of the third page. In dark, over a white window, the launcher's small gray text is hard to read (3.8, where text needs 4.5). May the second gray be a little stronger on the see-through material only? My pick is yes. Light stays as it is.
- 2026-12-27T01:30Z owner: Yes to all the proposed.
  - A few things:
  - These colors need to be standard tokens, not just arbitrary values used in components.
  - The shortcut color for a disabled item in a menu is too close to the enabled color.
- 2026-12-27T01:30Z agent, state: Read. The shortcut of a disabled item first, measured and drawn again; every color a token of the theme.
- 2026-12-27T01:35Z agent, iteration 3: Your remark on the disabled item is drawn, in the middle of the first page.
  - The whole item now fades together, its shortcut too. The shortcut of Paste is much fainter than the ones you can use, and still a little lighter than the word Paste.
  - Contrast: 1.8 against 5.3 in light, 2.2 against 6.3 in dark. Before, it was 2.5 and 3.3.
  - Tokens: yes. Every color you said yes to becomes a name in the theme, with its light and its dark value, and a check will refuse text in a color that has no name.
  - I am building the rest now, as you approved it. Is the disabled shortcut right like this?

## Done when

- [x] Measure both themes including yellow on white, give Apps guidance and track any needed change to the shared controls.

## Log

- 2026-12-23T14:25Z Files Table uses tertiary text for an empty folder and a folder it cannot open. At 1× the T855 review measured contrast against the content background of 2.12 to 1 in light and 2.54 to 1 in dark.
- 2026-12-23T14:26Z assigned: t454-spacing
- 2026-12-23T14:26Z The coordinator's plan. First the numbers, no change: the contrast of each text color we have on each background it stands on, light and dark, active and inactive window, and of the eight accents as text on white and on the dark content.
  - Then a proposal in the canvas, before and after side by side, for the owner to see: they have asked for fewer grays before, so the answer is likely one gray less and not one more. Accent as text needs a darker shade in light mode for yellow at least.
  - Disabled text stays apart from both.
- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z Started. First the numbers, read from the theme and the components on main; no change to the library before the owner has answered.
- 2026-12-23T14:54Z The numbers, computed from the theme on main (WCAG contrast; body text needs 4.5 to 1, large text 3 to 1). Light / dark. The apps' measured 2.12 and 2.54 for an empty folder agree: 2.09 and 2.50 computed.
  - Tertiary (30%): 2.0 to 2.1 / 2.1 to 2.7 on all 17 surfaces measured. It fails everywhere, and the design notes already say it is not for anything that must be read. The library uses it for a toolbar's subtitle, sidebar headers and counts, empty lists, menu shortcuts and group labels, the search field's icon, and a whole inactive toolbar.
  - Secondary (58%): 4.6 to 5.3 / 4.7 to 6.9 on every surface where the library draws it. An inactive window has the same surfaces but for the selected row: 4.8 to 5.1 / 5.3 to 6.2.
  - A third gray that reads is not possible: 4.5 to 1 needs 54 to 58% black in light, and secondary is 58%.
  - Placeholder: 4.5 / 6.1 on white and on the dark content, but 3.1 / 3.7 in a toolbar's search field.
  - Disabled controls: 2.4 to 2.7 in light. In dark 4.2 to 6.7, because they fade to 65% there and not 40%: a disabled label is then as strong as secondary text. The two are not apart in dark today.
  - The accent as text on white / on the dark content: yellow 1.9 / 7.0, orange 2.8 / 7.3, teal 3.1 / 6.7, green 3.2 / 6.5, blue 3.3 / 6.3, pink 3.8 / 5.3, red 3.9 / 5.2, violet 5.2 / 4.0; graphite, the Settings prototype's ninth, 3.3 / 6.2. In light only violet reads; in dark only violet does not.
  - Also found: white on the yellow accent (a list's unread count) is 1.9 / 2.9; the notice's orange text 3.1 in light.
- 2026-12-23T15:01Z preview: canvas kit/t862-faint-text: Faint text: two grays (compare); Faint text: Preview, menus, disabled (compare); Faint text: the accent as text (compare)
- 2026-12-23T15:01Z asked: Faint text: one gray less? The three pages in Open Preview show today and the proposal side by side. The third gray is too faint to read (about 2 to 1; text needs 4.5). The proposal drops it: counts, headers, empty folders and field placeholders take the second gray, and disabled things get one fade in light and dark. Yellow words on white (1.9 to 1) take a darker shade in light. You asked for lighter menu shortcuts in T125, so option 2 keeps those as they are. (1: All of it: two grays, menu shortcuts included, and the darker shade for accent words; 2: The same, but menu shortcuts stay lighter, as today; 3: Two grays, shortcuts included, but never the accent on words: actions are black or white; 4: Keep the three grays)
- 2026-12-23T15:02Z The proposal is on kit/t862-faint-text (2cb95516d and one correction after it), pushed with [skip ci]: kit/docs/proposals/faint-text.md and three canvas entries. No component and no token changed.
  - Two grays in place of three, one fade for what cannot be used, a darker shade for the accent as text in light. Why there is no better third gray: 4.5 to 1 needs 54 to 58% black in light, and secondary is 58%.
  - The owner's earlier word it touches: menu shortcuts lighter (T125). Shown both ways, and an option of the question.
  - Checked: types, the structure check, four entries rendered with 0 failed, the three pages' pictures read in light and dark. The copies' title, count and sidebar match the library's own window pixel for pixel; the empty text and the search field have the same ink and place. The contrasts read from the pixels agree with the computed ones to within 0.1.
  - Not checked: no workflow run, no Linux render, no real window.
  - Guidance for Apps is in the document and needs no answer: text a person may need is text-secondary, an action's label text-primary, no text-accent on words in light, isDisabled for what cannot be used.
- 2026-12-23T23:23Z A correction to the numbers of 14:54Z, from the launcher's panel measured in T1068: secondary reads on every opaque surface, but not always on the see-through material in dark.
  - Secondary there, dark: 5.6 to 5.7 over a dark wallpaper, 4.6 over a light one, 3.8 over a white window. The placeholder's gray: 4.3 to 4.5, 2.9 to 3.0, 2.3. My own computation for a menu over pure white agrees: 3.8 and 2.3.
  - The proposal helps the launcher's "Search", which is large text and needs 3: 2.9 becomes 4.6, 2.3 becomes 3.8.
  - It does not mend small secondary text over a white window in dark: the launcher's "Apps" today, a menu's shortcuts and group labels if they take secondary (2.1 today).
  - In the document, a9d03aea9 on kit/t862-faint-text. The question to the owner stays as asked.
- 2026-12-23T23:23Z Open, and kept with this task by the coordinator: that small secondary text on the material in dark, over a white window, is 3.8 to 1 and needs 4.5.
  - Three ways: primary for that text; the second gray at 68% on the material only; the material at 84% in dark and not 76%.
  - The coordinator's lean is the second gray at 68% on the material only. It keeps the rank between a title and its rows, which primary would lose, and leaves the material's look alone.
  - Not asked now, because the owner has this task's question open. When they have answered, it is shown in the same entry as one more pair, over a white window, with one sentence.
- 2026-12-23T23:23Z The pair for the open case is ready and hidden: the launcher over a white window, today and with the second gray at 68% on the material in dark. 7a6340c0d on kit/t862-faint-text, pushed with [skip ci].
  - Read from the pictures at scale 2, dark: "Apps" 3.84 becomes 4.60, the magnifier 3.98 becomes 4.77, an app's name stays at 6.63. Light is the same on both sides (5.3).
  - It is a copy of the launcher's panel, cut short under its rows, and shows the launcher only. A menu's shortcuts and group labels have the same case and are named in the document.
  - Tried in its place under the Settings pair of the second page: it fits, at 1040 points of the 1096 there are. Moving it there is all that is left when the owner has answered.
  - Checked: types, the structure check, five entries rendered with 0 failed, the pair read in light and dark. No workflow run, no Linux render.
- 2026-12-26T08:41Z The owner answered in the thread, 2026-12-26T08:41Z, in their words:
  - "I'm good with your proposals. Though when you say "2.4 light, 3.0 dark", should that be a standard color?"
  - "I don't think we should use the accent as text for now. Let's go with black/white."
  - "For when a window is in background, I think the sidebar text too should move to 2nd gray."
  - Next: the three points and the open case (small second-gray text on the material, dark, over a white window) drawn as the next iteration.
- 2026-12-26T08:41Z answered: I provided more feedback.
- 2026-12-26T08:46Z preview: canvas kit/t862-faint-text: Faint text: two grays (compare); Faint text: Preview, menus, disabled (compare); Faint text: actions, the launcher (compare)
- 2026-12-26T08:46Z asked: Faint text, second look: is it right as drawn? Your three points are in Open Preview: one standard color for disabled, black or white in place of the accent on words, and the sidebar in the second gray when its window is behind another. One thing is new, at the bottom of the third page. In dark, over a white window, the launcher's small gray text reads at 3.8, where text needs 4.5. A slightly stronger second gray, on the see-through material only, brings it to 4.5. (1: All of it, with the stronger gray on the see-through material; 2: All of it, but leave the launcher's gray as it is; 3: Not yet: I will say more in the thread)
- 2026-12-26T08:46Z The second look is posted, on kit/t862-faint-text at 3690ba805, pushed with [skip ci]. The library is unchanged.
  - Disabled: one named color, primary at 40%. A word or an icon takes it; a control with a surface fades whole by the same 40%. Read from the pictures: 2.4 to 2.5 light, 3.0 to 3.3 dark.
  - Accent: no words in it. Two places on main change with that: the "latest" badge in the Tasks app's thread, and a list's unread count on a row selected in the accent. The accents' darker shades are dropped.
  - Background window: the sidebar's names and icons in the second gray, 4.8 to 5.0 light, 5.4 to 6.6 dark.
  - Asked in the inbox, with the open case: the second gray at 68% on the see-through material, in dark.
  - main is merged into the branch (3db17d092).
  - Checked: types, the structure check, four entries rendered at scales 1 and 2 with 0 failed, the pages read in light and dark. The copied window has the library's inks; its table header differs in position and in one separator line.
  - Not checked: nothing on Linux, no workflow run.
- 2026-12-26T08:59Z The coordinator's word on the step after the owner's yes (#10799): one branch, one commit a step, so that one step can be taken back alone.
  - The order: the disabled color and its fade; the third gray and the placeholder's gray out; the sidebar; the two texts in the accent; the gray on the see-through material.
  - It starts from main once T642 is there, because T642 changes the list too. T1593 (sidebar rows) is also open on it.
  - The menu's caption in dark corrected from 6.6 to 6.2, as it is drawn: 01ac85a41, pushed with [skip ci].
- 2026-12-27T01:30Z answered: I provided feedback.
- 2026-12-27T01:30Z The owner answered in the thread, 2026-12-27T01:30Z, in their words:
  - "Yes to all the proposed."
  - "These colors need to be standard tokens, not just arbitrary values used in components."
  - "The shortcut color for a disabled item in a menu is too close to the enabled color."
  - The second is still a matter of design: measured and drawn again before anything in the library.
- 2026-12-27T01:30Z The owner's yes is there. What is settled is built now, one commit a step, from the thirty-fifth build on; the shortcut of a disabled item is drawn again first.
- 2026-12-27T01:31Z preview: canvas kit/t862-faint-text: Faint text: Preview, menus, disabled (compare); Faint text: two grays (compare); Faint text: actions, the launcher (compare)
- 2026-12-27T01:38Z started
- 2026-12-27T01:38Z The build has begun on kit/t862-build, from main, one commit a step.
  - Step 1 is committed there, not run yet: the color and the fade of what cannot be used, the same in light and dark. Rows of lists, tables and sidebars fade whole, so a disabled row's count or date is no longer stronger than its name.
  - The disabled shortcut of iteration 3 comes with it and needs no line of its own.
  - Next: the third gray and the placeholder's gray go.
- 2026-12-27T01:45Z The five steps are on kit/t862-build (2336d38dc), one commit each, and the website's copy of the theme in a sixth. Its first full run is started (arm64 and macOS).
  - Gone: the third gray, its solid twin, the placeholder's gray. New names: the disabled color, and the second gray for the see-through material.
  - A check refuses a text color that the theme does not name, and the accent on words. It reads the library, the shells and the apps.
  - On this Mac: types pass, and the components' 198 static tests. No picture of the library has been looked at yet.
- 2026-12-27T02:30Z The build's run is green, and its pictures are compared with main's: nothing changed without a reason in this task. Reported to the coordinator as ready.
  - Run 52039970132 on 2336d38dc against main's run 52032951670: 946 pictures, 324 equal, 622 changed, in 207 entries.
  - 131 entries have only stronger words, 50 no changed word (placeholders, icons, disabled fades), 24 stronger and some fainter (mostly sidebars in an inactive window), 2 only fainter, both disabled.
  - Contrast read from the pictures, light / dark: sidebar header and count 2.1 to 5.3 / 2.7 to 6.8; menu shortcut 2.1 to 5.3 / 2.7 to 8.5; toolbar subtitle 2.1 to 5.3 / 2.7 to 6.1; placeholder 4.4 to 5.3 / 4.5 to 6.1; a sidebar name in an inactive window 17.6 to 5.3 / 15.3 to 6.8.
  - The faintest are disabled: a list row's detail (1.7 / 2.1) and the Light button (1.7 / 2.0).
  - Not of this task: on a page with several password fields, all of them carry one accessible name, on main too. Told to the coordinator.
  - Not checked: x86_64; most prototype pages were read by numbers only.
- 2026-12-27T06:08Z checked: Measure both themes including yellow on white, give Apps guidance and track any needed change to the shared controls.
- 2026-12-27T06:08Z done

## Result

D250 is on main with the thirty-sixth build: text has two strengths and one color for what cannot be used, each a named token, and no words in the accent. The guidance for the apps is in the design page. What the measurements left, white on the yellow accent in a list's unread count, is T1973.

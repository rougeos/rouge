---
id: T1974
title: Sidebar — Keep the folder name and action visible beside a long badge
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-31T22:13Z
parent: T1690
preview: canvas kit/t1974-today: Sidebar: a long badge
---

## Goal

Files T1972 uses a selected Sidebar item with a folder icon, the name Vault, the badge Nicht verfügbar and a minus action. At 160 points the name vanishes and the minus sits outside the highlight. At 200 points the name reads V…. The English and Korean versions also lose most of the name at 160 points.

The missing folder still has a shortcut. A person deciding whether to remove it needs to know which folder it is. Give the shared control a way to keep the destination recognizable and the action within the selection. Coordinate the design with Files T1690 and T875.

## Thread

- 2026-12-27T06:44Z agent, iteration 1: A favorite whose folder is away shows its name, the word Unavailable and the remove button. In a narrow sidebar they do not all fit. What gives way?
  - A: the word fades, the name keeps up to 80 points
  - B: the word is left out unless all of it fits; the folder's icon still says it (my pick)
  - C: both get shorter
  - In each, the button stays inside the row. Look at the sidebars of 160 and 200 points, that is where they differ.
  - your turn: A, B or C?
- 2026-12-27T21:04Z agent: The entry has one more example, the last row of each sidebar: Vault unavailable with no button, as Files draws it once removal is in the menu. The question is unchanged.
- 2026-12-31T02:00Z agent: The preview is on today's version and opens quickly again. B is what the system does today, so choosing it changes nothing; A and C are in the preview only. The question is the same: A, B or C?
- 2026-12-31T06:51Z agent: The question again, complete, so that you need not look for it above. In the sidebar of Files you can keep folders you use often. When such a folder is away, for example on a disk that is not connected, its row shows the folder's name, the word "Unavailable" and a button to remove it. In a narrow sidebar the three do not fit. What should give way?
  - A: the word fades out at its end, and the name keeps more room
  - B: the word is left out unless all of it fits. The folder's icon still shows that it is away (my pick, since the name is what you need to decide)
  - C: the name and the word both get shorter
  - B is how the system works today, so choosing it changes nothing. Open Preview shows all three; they differ in the two narrow sidebars, 160 and 200 points
  - Your turn: A, B or C?
- 2026-12-31T13:22Z owner: I think I would try to avoid this altogether. Changing the icon and adding the button should be enough, and a tooltip can explain. At least for Files.
  - Now if later we DO need this for other programs. Say the count in mail. I would keep the number always visible and fade the main text.
- 2026-12-31T13:22Z agent, state: seen
- 2026-12-31T13:22Z agent: Clear, thank you. No word in the row: the changed icon, the button, and a tooltip that explains.
  - Counts already work the way you describe: the number always shows and the name fades.
  - The sidebar cannot show a tooltip on a row yet. That is being added now, then Files uses it.

## Done when

- [x] Compare the selected and unselected rows at 160 and 200 points in English, German and Korean. Ensure the name, status and action can be identified and the action stays inside the row.
- [x] Agree on the visual treatment with the owner, check the shared control and tell Apps how to use it.

## Log

- 2026-12-27T06:08Z assigned: t1974-sidebar-badge
- 2026-12-27T06:10Z started
- 2026-12-27T06:10Z Read the pictures and the component. Badge and actions refuse to shrink, the name shrinks to nothing. Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-27T06:13Z First drawing of the three forms is pushed (c5ce8cdc8). Hosted job gh-52067380308: type check, sidebar pictures and each row's measurements.
- 2026-12-27T06:35Z Entry 'Sidebar: a long badge' drawn on kit/t1974-sidebar-badge (f151d0fab7), hosted job gh-52069530406.
  - In all 150 measured rows the action ends 3 pt inside the row.
  - A keeps the name at its own width or 80 pt; the word fades first.
  - Pictures sent to kit-coordinator to look at before the round is posted.
- 2026-12-27T06:44Z preview: canvas kit/t1974-sidebar-badge: Sidebar: a long badge
- 2026-12-27T06:44Z Round posted (iteration 1). The coordinator's pick is B: in A a narrow sidebar is full of pieces of a word, and a long name is cut to 80 pt where there is room. After the pick: the word for a screen reader is bound in the core, with a check seen red.
- 2026-12-27T07:09Z Merged main (the 38th's fade) into the branch, f34689dd4, pushed. One conflict in sidebar.tsx, the name's style; no run, as the coordinator said. Waiting for the owner's answer to iteration 1.
- 2026-12-27T21:01Z T2194 with the updated T1690 menus removes the minus button from the example. Vault and the German status fit together at 200 points. At 160 points the status still crowds out the name, even without a button. Korean and English show only its beginning.
  - The narrow sidebar still needs a way to recognize the folder. The owner’s requested removal action now lives in the context menu.
- 2026-12-27T21:04Z Added a row with no button that cannot be opened (c73379f66, hosted job gh-52171008902).
  - B holds there: at 160 pt the word is left out and Vault shows whole, in en, de and ko; at 200 pt the German and Korean sidebars show how it looks when the word fits.
  - A reader: the word stays as the row's own text in the drawn tree. A real screen reader was not tried.
  - Main now has SidebarItem.badgeLabel (T2038), which puts the word in the row's name. After the pick, use it instead of a new core binding.
- 2026-12-27T21:04Z Settled with kit-coordinator: after the pick, a word badge without badgeLabel is put in the row's name too, since it may not be drawn. Counts stay as they are. Main is merged at the verification, not before.
- 2026-12-28T14:06Z t2060-lists: on kit/t2060-lists with the lean B (a word is left out unless it fits whole), now alone in sidebar.tsx's Middle style; the word is in the row's name without badgeLabel too. The other two forms are not brought over. A row that expands keeps its chevron beside its name (the round's drawing would have clipped it). Hosted run to come. The question stays open.
- 2026-12-28T14:41Z t2060-lists: gh-52311841795: sidebar-badge clean, 3 of 4 faults red for their line, the fourth (digits) only in the spoken name; its row now has a long name. Rerun gh-52317673950.
- 2026-12-28T15:26Z Trial tree found the long badge's entry too short and the clipped word measured. 931a5a008: stage 784; a word row's line box is a declared viewport (a group); the picture checks skip what it hides. Run gh-52325815935 pending.
- 2026-12-28T15:35Z gh-52325815935 (931a5a008) green: clippy, snapshots 155/155 at both scales, sidebar parts 94/0; the long badge's pictures looked at. Head 78f369911 (a comment) given to the Kit coordinator.
- 2026-12-28T15:44Z For the 64th: 7de3de5e3 hides a word badge from a screen reader; the extra group and viewport of 931a5a008 are gone with it. Run gh-52328931695.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:13Z gh-52332533840 (857765c15) green; with aria-hidden taken off the word, sidebar-badge.not-read alone goes red on all six word rows.
- 2026-12-31T01:58Z The round is brought onto today's main on kit/t1974-today: entry 'Sidebar: a long badge' with A, B and C as posted; B is what main draws. Types and the structure test pass; looked at in the focused canvas off screen, light and dark. Not posted: the preview is still the old branch.
- 2026-12-31T02:00Z preview: canvas kit/t1974-today: Sidebar: a long badge
- 2026-12-31T13:22Z Owner in the thread, 2026-12-31 13:22Z, which settles the round:
  - "I think I would try to avoid this altogether. Changing the icon and adding the button should be enough, and a tooltip can explain. At least for Files."
  - "Now if later we DO need this for other programs. Say the count in mail. I would keep the number always visible and fade the main text."
  - So neither A, B nor C for a folder that is away: no word in the row, but the changed icon, the button and a tooltip.
  - A count is so already: it always shows whole, and the name fades.
  - Missing in the library: a sidebar row cannot carry a tooltip. That is made now, for build 87. Files then takes the word out.
- 2026-12-31T13:22Z assigned: t1974-row-tooltip
- 2026-12-31T13:24Z Name for Apps: SidebarItem.tooltip?: Text. No list, table or grid of the library has such a field yet; 'description' is taken for words a screen reader hears and nothing draws (Button, menu entries), and this is drawn too. It is also the row's description to a screen reader. Being built on kit/t1974-row-tooltip; not on main yet.
- 2026-12-31T13:31Z Built on kit/t1974-row-tooltip (26e069faa3): a row's tooltip, shown by one listener on the whole sidebar and none for a sidebar without tooltips. It needed one small change under the library: a row template can now bind aria-description. Hosted trial gh-52973585542 running (the sidebar checks, green and then with the change taken out).
- 2026-12-31T13:56Z Head 81c25517e4. Hosted trial gh-52975437326: the tooltip check is green (11 lines), red with the change taken out, and red on the button lines with the exception for buttons removed. Looked at the pictures, light and dark. Whole kit run 52977126417 started (with x86_64 and macOS).
- 2026-12-31T15:17Z Ready for the Kit coordinator, head 81c25517e4 on kit/t1974-row-tooltip. Whole kit run 52977126417 green on every job run, x86_64, arm64 and macOS; no FAIL lines. The tooltip check's 11 lines pass on both processors. Canvas entry 'Sidebar: a long badge' has a folder that is away the new way (looked at off screen, light and dark). Not proven: right-to-left, a real screen reader.
- 2026-12-31T15:25Z The row's tooltip is read, its pictures looked at, and joined into build 87 (95c3c375a9): SidebarItem.tooltip. Its whole run 52977126417 passed on both processors.
  - Left: Files uses it (Apps), then seen on an image. Known gap: on a row that expands, the tooltip also shows over its arrow.
- 2026-12-31T17:05Z No agent is at work on it: the piece is finished and in build 87. Its whole kit run 52995873507 is green on arm64 and in its x86_64 half; the task is looked at again when the build lands on main.
- 2026-12-31T18:45Z No agent is at work on it: the piece is finished and in build 87 (538424b461), whose last whole runs on both processors are going (kit 53018120466, desktop 53018124087). Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: Files takes the word out of the row and gives the tooltip (Apps), then a look on an image.
- 2026-12-31T22:13Z checked: Compare the selected and unselected rows at 160 and 200 points in English, German and Korean. Ensure the name, status and action can be identified and the action stays inside the row.
- 2026-12-31T22:13Z checked: Agree on the visual treatment with the owner, check the shared control and tell Apps how to use it.
- 2026-12-31T22:13Z done

## Result

On main with the desktop's 87th build (8c1d063d72): a sidebar's row can carry a tooltip, a count always shows whole and the name fades, and the action stays inside the row. The pictures show it at three widths in English, German and Korean.
The owner settled the look on 2026-12-31: for a folder that is away, the changed icon and the button, with a tooltip that explains.
Files uses it with its favorites (T1690), once the owner has answered there. Known gap: on a row that expands, the tooltip also shows over its arrow.

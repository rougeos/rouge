---
id: T1084
title: VoiceOver in lists, tables and sidebars: the arrows say the row, and the press takes it
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

On macOS, a person who uses VoiceOver arrows through one of our lists and hears nothing. The selection moves, but no row is said.

Heard on the macOS test VM on 2026-12-23, beside the Mac's own table, which says each row. It is older than T1058, which found it.

**In this order** (kit coordinator, 2026-12-23):

1. The plain arrows say the row, in a list, a table and a sidebar.
2. VoiceOver's press on a table's cell does nothing. It has to take the row.
3. In a sidebar VoiceOver says "image" where it should say the row's name.
4. In a list a group, said as "scroll area", stands between the list and its rows. A person has to go in twice.

**What is known of the cause:**

- The renderer tells a change of selection on macOS only for roles that count as items. A table's row is not one of them. Read in the code, not tried.
- A list's rows do count, so its silence has another cause. That one is found first, before anything is written.

**Limits:**

- Linux stays as it is.
- A change of the renderer is a patch under `kit/patches/rune/proposed/`, from the fork's next pin.

## Done when

- [x] With VoiceOver on, the plain arrows in a list, a table and a sidebar say each row they come to, as in the Mac's own table.
- [x] VoiceOver's press on a table's cell selects its row.
- [x] In a sidebar VoiceOver says the row's name, not image.
- [x] A person goes into a list once to be at its rows.
- [x] On Linux a reader is told what it is told today: the reader checks there pass unchanged.

## Log

- 2026-12-23T22:34Z What is told as the arrows move, read from another process on the macOS test VM with a small observer, and then tried apart with a window of my own that varies one thing at a time.
  - The Mac's own table tells that its selected rows changed, and VoiceOver says the row.
  - Our table tells nothing at all, as the code said.
  - Our list and sidebar do tell it, with the right row, and VoiceOver is silent all the same.
  - The list's own cause, found: on a list VoiceOver listens for a change of the selected children. Told that, it says Bravo, (2 of 4). Told a change of rows, as the renderer does, it says nothing. Tried with the rows held by the list directly.
  - The sidebar and the table have another cause still, as my own table is silent too with its rows held directly. That is next.
- 2026-12-23T22:39Z Both causes of the silent arrows are found, each tried alone in a window of my own on the macOS test VM.
  - A list: VoiceOver wants to be told that its selected children changed. The renderer tells a change of rows.
  - A table and an outline (our sidebar): a change of rows is right, but VoiceOver says the row only if the table also names its columns. Names of rows, the focused flag, the row's subrole and the selected children made no difference.
  - Both hold with the group, the scroll area and the group a row that our lists have in between.
  - With only a group a row between, a list's row is also said with its count, as Bravo, (2 of 4).
- 2026-12-23T22:47Z The shape of the repair, each part tried first in a window of my own on the macOS test VM, with the Mac's own table beside it.
  - Arrows: a list tells a change of its selected children; a table and a sidebar tell a change of rows and name their columns. Any element may stand for a column, and VoiceOver reads as many cells as there are columns.
  - Press on a cell: it arrives if the cell offers one. The cell will hand it to its row.
  - Sidebar: VoiceOver reads a row's first child as its first column, which is the icon. An icon without a name is left out of a sidebar's row.
  - List: with the rows directly in the list a person goes in once and hears Bravo, (2 of 4). VoiceOver then selects each row its cursor comes to, as in the Mac's own table, and the renderer answers with a click.
  - That would start a row whose press does more than select, a launcher's result for one. So a list's row does not offer to be selected, only to be pressed. Tried: nothing is sent on arriving, and the press reaches the row.
- 2026-12-23T22:49Z Where the levels come from: the renderer tells every plain box that has a key as a group. The scroll bar's area and the slot of each row have keys, and so has the sidebar's icon, told as an image without a name.
  - Plan: one patch of the renderer, in its macOS half only, so Linux cannot change.
  - Unnamed groups and scroll areas between a list, table or outline and its rows are left out on macOS, and so are unnamed images in a row. The tree below keeps them, so clipping stays.
  - A list tells its selected children, a table and an outline their rows, and those two name their columns.
  - A press on a cell goes to its row.
  - A list's and an outline's row does not offer to be selected, only to be pressed.
- 2026-12-23T22:54Z The renderer patch is written and on the work branch: kit/patches/rune/proposed/voiceover-list-rows-macos.patch, from 24870d5b4. It changes the macOS bridge only.
  - A macOS trial of it is running: 51457659098 on kit/t1084-mac-trial (21c702915). It compiles the patch for the first time.
  - An outline that names itself as its one column is said too, tried in my own window, so an outline needs no real column.
  - Also written, not run yet: os.mac.reader-rows, a check in the workflow that reads a list, a table and a sidebar as a client does. It lands with the pin that holds the patch, and fails before it.
- 2026-12-23T22:55Z Heard on the macOS test VM, in my own window: with the focus in a search field and a list, table or outline below it changing its selection, VoiceOver stays on the field and says no row. So the new notices add no speech where the focus is elsewhere.
  - It also means that a result chosen under a search field is not said on macOS. That was so before, and is not part of this task.
- 2026-12-23T23:11Z All four points are heard right on the macOS test VM, with the patched module of run 51457659098 (43 PASS, 0 FAIL, 1 KNOWN: T621, as before the patch).
  - Arrows: each row is said in the list (Bravo, (2 of 4)), the table and the sidebar, in the accent look and the gray one. A sidebar's row that opens says row 2 expanded, and the row inside it by its name.
  - Press: with VoiceOver's cursor inside, it takes the row just said, 6 of 6: two in each of list, table and sidebar. Moving the cursor selects nothing.
  - Sidebar: the row's name, never image. List: one step in, and the person is at Alpha, (1 of 4).
  - On Linux nothing changed: gh-51458192159, built with the patch, 232 PASS, 0 FAIL. The two stored trees a reader is given are identical, 114 and 312 objects.
  - Seen, and left as it is: with VoiceOver's cursor on the table itself and not inside it, a press clicks the middle of the table. It did so before, and the Mac's own table does the same.
  - Next: the new check on the runner, and a long table with several columns.
- 2026-12-23T23:29Z The second trial, 51460899007: the product's lines are as before (42 PASS, 0 FAIL, 1 KNOWN), and my new check failed on its own helper, which did not compile. Repaired; the check now prints the compiler's words. The next trial takes the module of this run, as only the check changed.
  - Heard in a table of 30 rows and two columns, eight of them in view or so: the arrows say each row whole (Invoice 9 333 KB), past the visible edge too.
  - An older fault, found there and the same with the module from before the patch: VoiceOver's own cursor stops at the last row that is built (row 13 of 30), and says Row 11 of 13. The rows beyond are not in the tree. Not part of this task.
  - Still to hear, before and after: a long list, where the patch took a scroll area out of VoiceOver's way.
- 2026-12-23T23:41Z Heard before and after in a list and a sidebar of 40 rows, on the macOS test VM. The arrows were silent and are said; scroll area, group and image are gone.
  - The patch had added a wrong count there, which is repaired: a list that scrolls holds only the rows near its view, so VoiceOver said Item 3, (4 of 12) in a list of 40.
  - A row can state its own place. Tried in my own window: stated as 12 of 40 it is said so, and 0 of 0 is left unsaid. -1 is read as an enormous number.
  - Now a list's row states its place when the renderer knows it. In a list that scrolls and does not know it, it states 0 of 0, and VoiceOver says the name alone, as in the Mac's own table. A list whose rows are all there is still counted.
  - An older fault, the same before the patch, for a task of its own: rows out of view are not in the tree. VoiceOver's own cursor stops at the last one that is, skips rows in a long sidebar as it scrolls, and says Row 11 of 13 on the way into a table of 30.
  - The full trial with this part is running, on 64d-something of kit/t1084-mac-trial; the check os.mac.reader-rows runs in it.
- 2026-12-23T23:41Z Correction to the entry before: the full trial runs on 9bcd2faa0 of kit/t1084-mac-trial (the hash given there was not a real one). The patch and the check it carries are the head of kit/t1084-reader-lists.
  - The run before it, 51464432222, failed on my check alone: the app builds its tree when it is first asked for, so the first read found no list. The check now asks again for up to 10 seconds.
- 2026-12-23T23:43Z Heard with the module from before the patch, a list of 40 rows, VoiceOver's own cursor moved straight after the plain arrows: the six arrows say no row, and Control-Option-Down leaves the list for the button beside it.
  - The same pass with the patch's second part waits for the module of the trial on 9bcd2faa0, which is still running.
- 2026-12-23T23:55Z checked: With VoiceOver on, the plain arrows in a list, a table and a sidebar say each row they come to, as in the Mac's own table.
- 2026-12-23T23:55Z checked: VoiceOver's press on a table's cell selects its row.
- 2026-12-23T23:55Z checked: In a sidebar VoiceOver says the row's name, not image.
- 2026-12-23T23:55Z checked: A person goes into a list once to be at its rows.
- 2026-12-23T23:55Z checked: On Linux a reader is told what it is told today: the reader checks there pass unchanged.
- 2026-12-23T23:55Z Ready for review: kit/t1084-reader-lists at 55d558845, merged with main. The full macOS trial passes with the whole patch, run 51465776765: 52 PASS, 0 FAIL, 1 KNOWN (T621), and nine of the 52 are the new os.mac.reader-rows.
  - Heard with that module on the macOS test VM.
  - A list of 40 rows: each arrow says the name alone (Item 4 to Item 9), with no wrong count. VoiceOver's own cursor goes on from there (Item 10, 11, 12), and its press selects the row it said.
  - A list of four is still counted (Bravo, (2 of 4)). The table and the sidebar say each row.
  - Linux: gh-51458192159 ran with the patch's first part, 232 PASS and 0 FAIL, the compared trees identical. The second part changes the macOS bridge only, so it was not run again there.
  - Not verified: a real screen reader on Linux; the merge with main has had no run of its own; the renderer's own tests were not compiled, and one assertion in them is changed.
  - The new check fails on a pin without the patch: the branch lands together with the pin that holds it.
  - Older faults, the same before the patch, not repaired here.
  - Rows out of view are not in the tree, so VoiceOver's own cursor stops at the last row that is (Item 12 of 40), and a table of 30 is Row 11 of 13.
  - A table's header counts as a row: Row 3 of 5 for the second of four.
  - A result chosen under a search field is not said while the focus is in the field.
- 2026-12-23T23:55Z Read by the coordinator with the patch, and accepted. It lands with the renderer's next pin, in the seventh tree.
- 2026-12-23T23:56Z Read and accepted by the kit coordinator. The patch goes into the renderer's next pin, and the branch lands with it. The older faults go on as T1121 (rows out of view) and T1122 (the header in the count; a result under a search field).
- 2026-12-24T01:37Z Nothing is left to do on this side: accepted by the kit coordinator, and waiting for the renderer's next pin, with which the branch lands.
- 2026-12-24T03:17Z blocked: Finished and accepted. Waits for the renderer's next pin, with which it lands together with T1121.
- 2026-12-24T03:28Z blocked: Accepted. Closes when the joint tree kit/joint-g1 lands.
- 2026-12-24T05:05Z done

## Result

On main in 047e05c9e; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS), the reader checks on macOS among them.

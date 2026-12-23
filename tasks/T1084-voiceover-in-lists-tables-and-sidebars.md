---
id: T1084
title: VoiceOver in lists, tables and sidebars: the arrows say the row, and the press takes it
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T23:11Z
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

- [ ] With VoiceOver on, the plain arrows in a list, a table and a sidebar say each row they come to, as in the Mac's own table.
- [ ] VoiceOver's press on a table's cell selects its row.
- [ ] In a sidebar VoiceOver says the row's name, not image.
- [ ] A person goes into a list once to be at its rows.
- [ ] On Linux a reader is told what it is told today: the reader checks there pass unchanged.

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

---
id: T1084
title: VoiceOver in lists, tables and sidebars: the arrows say the row, and the press takes it
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T22:39Z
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

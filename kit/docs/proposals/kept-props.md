# What the core keeps of what it was sent (T1100)

**State:** written 2026-12-24, on what T566 left. Changes 1 (T1145) and 2 (T1100) are built since, and
[lists.md](../lists.md), "What a record weighs" and "Equal class lists are one", says what they gave. Change 3 is not
built. The rest of this page is as it was written before them.

T1100 asks to keep equal class lists once. The count says that this is worth doing, but that a list's
records weigh more, so they should come first.

## What was measured

The batches that Tasks, Files, Messages and 41 canvas entries really send were recorded on hosted runners
and applied again to an empty tree, three ways by turns, 15 times each: as now, without class lists, and
with each different class list read and held once. "Held" counts the pieces of memory asked for, as the C
library rounds them; it is not the private memory of a running app, which is still to be measured.

| Held at the end | Now | Class lists once |
| --- | --- | --- |
| Tasks, its first batch: 748 elements, 76 class lists | 3.7 MB | 2.0 MB |
| Canvas, after 41 entries | 6.5 MB | 5.0 MB |
| Files, 3,000 files: 49 elements | 10.8 MB | 10.7 MB |
| Messages: 30 elements | 1.4 MB | 1.3 MB |

| Read and applied, medians | arm64 | x86_64 |
| --- | --- | --- |
| Tasks, its first batch | 3.8 to 2.7 ms | 3.3 to 2.3 ms |
| Canvas, all 50 batches | 125 to 100 ms | 111 to 88 ms |
| Files, all batches | 8.7 to 8.8 ms | 7.5 to 7.4 ms |

Then what is held was weighed by kind, and again in a closer form: an object as a list of values, its names
held once for all objects with the same ones.

| | Held now | Closer form |
| --- | --- | --- |
| Files, 3,002 records | 9.9 MB | 2.8 MB |
| Messages, 616 records | 0.73 MB | 0.37 MB |
| Tasks, 83 records | 0.31 MB | 0.11 MB |
| Tasks, sent props, all | 1.8 MB | 0.59 MB |
| Tasks, sent props without class lists | 0.78 MB | 0.24 MB |

A file's record is 235 bytes as text and 3.4 KB as held: 17 names written out again in each record, in a
map made for changing.

## What an element would weigh

An element of the tree is 272 bytes and stays so: its class list is already one pointer. What goes is
beside it. In Tasks that is about 1.5 KB for the list as it was sent and 1.3 KB for the list as it was
read, for each of the 704 elements that have one. With the closer form too, what is kept of an element's
sent props goes from about 2.5 KB to about 0.3 KB.

## What it costs in the reconciler

Nothing. It already sends each different class list once, by number (`st`, then `tws`), and would go on
sending the same bytes. The copies are made in the core: the table puts the whole list back into every
element, which then reads it again.

## The changes, in order

1. **A list's records in the closer form.** 7.1 MB off Files at 3,000 files, and it grows with the folder:
   about 28 MB at 12,000, if it grows evenly. The records are read by the template's bindings, the row's key and the
   named icons and pictures, all by a field's name. Each binding would find its field's place once for a
   shape and not once a row. A record whose fields differ has a shape of its own.
2. **Class lists once.** The table keeps each list with what it reads to, and an element holds a pointer to
   it. 1.7 MB off Tasks, and about a quarter less time to read and apply a first batch.
3. **The other sent props in the closer form.** About 0.54 MB more off Tasks. Only if 1 has made the form
   and it costs nothing more.

Two things to hold to in 2:

- **The table must not keep what it read for ever.** It never forgets a list, by design. 41 canvas entries
  defined 623 of them, 2.7 MB as sent and read. So it keeps what it read only while an element uses it, and reads it again
  if it is wanted later.
- **A list with a part that cannot be read** is named once for each kind of element today. That stays: what
  was wrong is kept with the list, and said when an element of a new kind takes it.

## What is not known

- What this does to an app's private memory. In T566 it followed the count well for lists and less for
  Tasks (3.4 MB of 147.8).
- Whether a row is built as fast from the closer form. It should be no slower, since a field's place is
  known, but it has not been written. T566's by-turns runs would judge it: first frame of a list, a scroll
  through 1,200 rows, a change to every row.
- Time to read a batch of records into the closer form. It must not pass today's 7 ms for 3,000 files.

## The recommendation

Do 1 first, as a task of its own: it is the only one that passes the bar set for T566, at least 4 MB off an
app in use. Then 2, for the time as much as for the memory. Leave 3 until 1 is there.

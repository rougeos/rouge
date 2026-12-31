popup: an anchored_fit box can end on a snap area

`El::anchored_fit_to_snap_areas(after)`: where `anchored_fit` shortens an overlay in height, it ends
`after` points below a snap area inside it, the lowest the room takes. A list whose rows are snap
areas then opens ending on a whole row, whatever else is between them, in the first frame it is
drawn. An overlay that is not shortened is not touched, and without the call nothing changes.

Against pin-2026-12-26r (d6837cfec). Changelog line: changelog/unreleased/popup-anchored-fit-snap-areas.md.

Known: a list held by a `max_h` instead of a placement (context menu, select) or in a surface of its
own is not covered; the framework rounds those to a whole number of rows from the top, so a separator
or a heading can leave their end area taller as they open.

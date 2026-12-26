popup: an anchored_fit box can be shortened by whole steps

`El::anchored_fit_step(fixed, step)`: where `anchored_fit` shortens an overlay, its height is rounded
down to `fixed + n * step`. For a list of rows of one height, which then ends on a whole row in the
first frame it is drawn. An overlay that is not shortened is not touched, and without the call nothing
changes.

Against pin-2026-12-26r (d6837cfec). Changelog line: changelog/unreleased/popup-anchored-fit-step.md.

scroll: a scroll fade's top and bottom strips can stop at whole snap areas

`ScrollFade::whole()`: a strip that would cut a snap area is widened to that area's far edge, in the
frame from the scroll offset, so a list of rows with a hard strip shows only whole rows at any height.
`ScrollPos::past` says how far each strip reached, for what is drawn in its middle. The clip takes no
list of its own: the areas the scroller already snaps to are its stops.

Against pin-2026-12-26r (d6837cfec), independent of anchored-fit-snap-areas.patch.
Changelog line: changelog/unreleased/popup-scroll-fade-whole.md.

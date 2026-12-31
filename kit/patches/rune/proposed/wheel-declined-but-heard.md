# A wheel handler that lets a delta scroll and still hears the stroke

`Tx::scroll_wheel_and_listen(event)`, for an `on_wheel` handler that has not yet judged whether a
stroke is its own (kit's swipes judge after 4 points; T973): the delta scrolls as if the handler
had declined it, the renderer picks the target by its own rules, and the handler hears the next
delta too. `event` is the delta at hand, one that holds what was kept back, or a cancelled end that
lets go of the scrolling when the handler takes the stroke over. A handler that makes no such call
runs as before.

The one change for others: where the scrolling already locked an axis for a listening handler, a
decline gives it the rest of the stroke on that axis, and no other handler is asked.

Against `df36ae95ba` (the fork's `patched-2026-12-31a`: 831390ff29 with `snap-on-glide`,
`fling-after-lift` and `scroll-left-out`); it applies to 831390ff29 alone as well. It changes
`rune-el/src/el/tx/scroll.rs`, which the first two change too, in another place. Its tests are
beside the renderer's own (`wheel_forward_tests.rs`) and have never been compiled; what proves it
here is `crates/backend-rune/src/swipe_replay.rs`.

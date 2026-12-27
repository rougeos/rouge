# A flick lands on a snap point on its own glide

`ScrollPhysics::snap_on_glide`, off in every preset. A flick on a scroll-snapping view keeps the
physics' curve and speed and runs it a little longer or shorter, so that it comes to rest on the
snap point, where the renderer otherwise pulls it there on a spring. Kit sets it: a long menu
scrolls as any list does and ends on a whole row (T1543).

A slow lift with more than twice its own distance to go still settles on the spring.

Against d6837cfec (`pin-2026-12-26r`).

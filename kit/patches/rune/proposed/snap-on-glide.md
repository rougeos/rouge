# A flick lands on a snap point on its own glide

Two additions, both off unless asked for.

- `ScrollPhysics::snap_on_glide`: a flick on a scroll-snapping view keeps the physics' curve and
  speed and runs it a little longer or shorter, so that it comes to rest on the snap point, where
  the renderer otherwise pulls it there on a spring. A slow lift with more than twice its own
  distance to go still settles on the spring.
- `ScrollFling::without_snap`: a fling an app asks for that does not snap. A steady scroll with
  almost no deceleration is otherwise sent straight to the far end.

Kit sets both (T1543): a long menu scrolls as any list does and ends on a whole row, also after
the scroll of a pointer resting on an arrow.

Against d6837cfec (`pin-2026-12-26r`).

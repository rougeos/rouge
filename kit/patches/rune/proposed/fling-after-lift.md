# A fling that waits for the fingers to lift

Two options of `Tx::fling_with`, both off unless asked for.

- `ScrollFling::after_lift`: asked while a trackpad gesture is open (began, not ended, however
  long the fingers rest), the fling waits and starts at the lift. A lift that throws the view
  drops it: the glide is the hand's. With no gesture open, as with a mouse wheel, it starts at once.
- `ScrollFling::unless_held`: asked while a gesture is open, the fling is dropped, with a waiting
  one for the same key.

Kit sets both (T1543): the scroll of a pointer resting on a long menu's arrow started under two
fingers that held a scroll still.

After `snap-on-glide.patch`, against d6837cfec (`pin-2026-12-26r`).

# The menu bar

A piece of the shell (T430): the black band along the top of the screen, started by the
compositor from its piece file (`kit/docs/shell-surfaces.md`). What it shows is in
`src/topBar.tsx`; the middle of the bar, the overlay of a system change, in `src/barCenter.tsx`
(T555, the design settled in T194). Its checks are `test/menubar.py`; its canvas entries are in
`src/topBar.canvas.tsx`.

## Known limits

- Reduced motion: the bar cannot read the setting yet (it comes with the system's values, T556),
  so the overlay's pill grows as it always does, and what changes is only what the renderer does
  to moves under reduced motion; the prototype's own reduced form, a fade at its place, is not
  built.
- The surface's clear part is cheap enough (T555, T573; `test/frame_cost.py`, run by hand, since a
  timing figure on a shared runner proves nothing). A first reading on 2026-12-22 gave 3.4 ms a
  frame more for this 126 pt surface than for a 28 pt one on the CPU painter, at 2560 by 1600 and
  1.75 with a window moving under the bar's clear part. It was one round, and it was the day:
  five interleaved rounds the same evening gave medians of 5.03 ms for both (the rounds of either
  scatter by 1 to 2 ms), 0.30 against 0.57 ms for a frame redrawn whole with no window, and
  nothing on the GPU painter. So the compositor is not told which part of the surface is drawn:
  that work (T573) was built, measured and left on its branch, where it saved about half a
  millisecond on the bar's own frames on the CPU painter and cost about 0.8 ms on the GPU one.
  A later piece with a much larger clear margin measures again before it assumes either.
- The first pill after an empty shader cache is late (T577): the graphics driver compiles the
  pipeline of the content's blur at its first use, about 0.7 s of one core on the remote machine
  with software rendering (black on screen 0.75 to 0.8 s after the change, against about 0.2 s),
  and more on a hosted runner, whose cache is empty at every run. Every later process pays about
  70 ms once, at its first blur, even from the cache. The renderer's own warm-up of effects is
  refused on a software adapter, so T577 adds an opt-in to the renderer and names the effects the
  library draws. Until then `menubar.caps-lock-pill.on-time` is KNOWN where the cache is empty.

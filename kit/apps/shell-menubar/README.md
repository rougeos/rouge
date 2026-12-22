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
- The surface's clear part costs the CPU painter (T555; measured 2026-12-22, remote job
  20261222-195944-ebf1, `test/frame_cost.py`): at 2560 by 1600 and 1.75, with a window moving
  under the bar's clear part, the median and worst frame took 4.05 and 7.84 ms with `main`'s
  28 pt surface and 7.42 and 11.89 ms with this 126 pt one on pixman; 0.23 and 5.75 against 0.27
  and 3.06 ms on gles (llvmpipe), within noise. The compositor blends the clear rows wherever
  something under them changes. T573 lifts it: the piece tells the compositor which part of its
  surface is drawn, and nothing else is blended. `test/frame_cost.py` is its check, run by hand
  (a timing figure on a shared runner proves nothing).
- The first pill after an empty shader cache is late (T577): the graphics driver compiles the
  pipeline of the content's blur at its first use, about 0.7 s of one core on the remote machine
  with software rendering (black on screen 0.75 to 0.8 s after the change, against about 0.2 s),
  and more on a hosted runner, whose cache is empty at every run. Every later process pays about
  70 ms once, at its first blur, even from the cache. The renderer's own warm-up of effects is
  refused on a software adapter, so T577 adds an opt-in to the renderer and names the effects the
  library draws. Until then `menubar.caps-lock-pill.on-time` is KNOWN where the cache is empty.

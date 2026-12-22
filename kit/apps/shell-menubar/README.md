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
- The surface's clear part costs the CPU painter (T555; measured 2026-12-22 on the remote build
  machine, `test/frame_cost.py`): at 2560 by 1600 and 1.75, with a window moving
  under the bar's clear part, the median and worst frame took 4.05 and 7.84 ms with `main`'s
  28 pt surface and 7.42 and 11.89 ms with this 126 pt one on pixman; 0.23 and 5.75 against 0.27
  and 3.06 ms on gles (llvmpipe), within noise. The compositor blends the clear rows wherever
  something under them changes. T573 lifts it: the piece tells the compositor which part of its
  surface is drawn, and nothing else is blended. `test/frame_cost.py` is its check, run by hand
  (a timing figure on a shared runner proves nothing).
- The first pill after an empty shader cache is late with software rendering (T577; measured
  2026-12-22 on the remote build machine, 2 CPUs, each bar with an empty cache). The graphics
  driver compiles the shaders of a blurred fade at its first draw, on the drawing thread (about
  0.7 s of its CPU there), so the pill is black 0.72 to 0.82 s after the change, against about
  0.2 s with a filled cache. Compiling the renderer's pipelines ahead in the background does not
  help: with any set of them warmed the first pill took the same, and the warm cost about 40 MB
  (70 MB for every effect) and 80 to 175 ms of CPU. One unseen draw of the pill's fade at start
  does help (0.25 s), for about 550 ms of the drawing thread at start and 30 MB; it is not built,
  as the product draws on a GPU, where the first pill's time is not measured yet. So
  `menubar.caps-lock-pill.on-time` is KNOWN where the cache is empty (a hosted runner's always is).

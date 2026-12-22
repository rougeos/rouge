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
- The first pill of a session is late (T577): on the remote machine, with the CPU painter at 2 and
  4 CPUs, it is black on screen 0.75 to 0.8 s after the change, and every later one, even in a
  freshly started bar, in about 0.2 s. A read of the bar's inspect tree during that first
  appearance took 0.63 s, so something in the bar is busy then. Why is not known yet; T577 breaks
  it down from a trace and removes it. Until then the Caps Lock check's bound (1.5 s) holds the
  first appearance as it is.

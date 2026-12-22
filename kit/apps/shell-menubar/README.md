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

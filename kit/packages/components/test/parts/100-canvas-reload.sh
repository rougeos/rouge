# The canvas in dev mode keeps its tree through every kind of hot reload: a component, the
# barrel with it, an entry file added and deleted, overlapping saves, a program reload, the
# renderer, many files at once (T278; a dev-mode canvas of its own).
part canvas-reload 4
run() { timeout 600 python3 apps/canvas/test/reload.py; }

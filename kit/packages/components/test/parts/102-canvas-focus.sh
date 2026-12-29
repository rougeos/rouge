# The window of a task's preview: each page it names is a tab that is seen, on as many lines as needed; a new list
# of pages opens on its first (T1616, T2557).
part canvas-focus 5
run() { timeout 300 python3 apps/canvas/test/focus.py; }

# The window of a task's preview: more than three pages are a menu, each of which can be shown; a new list
# of pages opens on its first (T1616).
part canvas-focus 5
run() { timeout 300 python3 apps/canvas/test/focus.py; }

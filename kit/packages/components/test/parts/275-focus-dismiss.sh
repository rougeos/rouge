# An open menu, popover, select and context menu close when their window stops being the focused
# one, under our compositor: a press on the desktop, another window opening, a press on it; a
# dialog stays, a select inside it closes (T560). UNJUDGED without the compositor's binary.
part focus-dismiss 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry focusDismiss.tsx --css app.css --out dist/focus_dismiss.mjs); }
run() { timeout 240 python3 packages/components/test/focus_dismiss.py; }

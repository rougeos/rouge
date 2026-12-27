# A dialog's second choice: where it stands with room and without, what has the focus at the
# opening, its keys, the disabled ones and one press (T1664).
part dialog-choice 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dialogChoice.tsx --css app.css --out dist/dialogChoice.mjs); }
run() { timeout 300 python3 packages/components/test/dialog_choice.py; }

# The progress bar in motion: the fill goes evenly to each new share and never past it, and while the
# total is not known segments cross the track without stopping anew (T804).
part progress-bar 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry progressBar.tsx --css app.css --out dist/progressBar.mjs); }
run() { timeout 200 python3 packages/components/test/progress_bar.py; }

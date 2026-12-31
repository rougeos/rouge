# Two fingers swiped over a slider under our compositor: the value by the fingers' travel, the page
# left alone, and every stroke that is not the slider's (T2900). UNJUDGED without the compositor.
part slider-swipe 3
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry sliderSwipe.tsx --css app.css --out dist/sliderSwipe.mjs)
}
run() { timeout 200 python3 packages/components/test/slider_swipe.py; }

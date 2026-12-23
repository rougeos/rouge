# The first frame of a window that makes its picture at the size it is shown (useViewSize under
# `<Window isLoading>`): it holds the picture, made once, at the size and the scale of that frame
# (T865). FAIL without the renderer's `fit_held_present`.
part first-size 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstSize.tsx --css app.css --out dist/firstSize.mjs); }
run() { timeout 240 python3 packages/components/test/first_size.py; }

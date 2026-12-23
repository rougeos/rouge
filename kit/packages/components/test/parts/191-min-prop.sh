# The smallest size a window gives itself (`<Window minSize>`): a person's drag and a size asked stop
# at it, a window smaller than a new one grows to it, and none given is the declared one (T439).
part min-prop 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry minSize.tsx --css app.css --out dist/minSize.mjs); }
run() { timeout 180 python3 packages/components/test/window_min_prop.py; }

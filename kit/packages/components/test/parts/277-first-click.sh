# The press that brings a window forward moves no caret, drops no selection and runs no destructive
# button, and the app is told which press it was (D213, T2210). On our compositor; UNJUDGED without
# its binary.
part first-click 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstClick.tsx --css app.css --out dist/first_click.mjs); }
run() { timeout 200 python3 packages/components/test/first_click.py; }

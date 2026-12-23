# The scale a component reads (useDisplayScale) as its display's scale changes under it, in a
# window and in a shell surface of the session's compositor, and in a window of ours (T762). The
# cases on ours are UNJUDGED without the compositor's binary.
part display-scale 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry displayScale.tsx --css app.css --out dist/displayScale.mjs); }
run() { timeout 300 python3 packages/components/test/display_scale.py; }

# Two fingers resting on the touchpad stop a glide at once and hold a return past an end, one
# finger does not (T449). Our compositor only (sway cannot make a hold): UNJUDGED without its
# binary, FAIL on main. It uses the flick's test app.
part hold 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry flick.tsx --css app.css --out dist/flick.mjs); }
run() { timeout 180 python3 packages/components/test/hold.py; }

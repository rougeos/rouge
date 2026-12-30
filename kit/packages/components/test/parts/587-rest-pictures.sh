# A window that has rested shows all that it showed: the pointer hovers, the window rests past the
# renderer's two seconds, the pointer hovers again (test/rest_pictures.py, T2749). Our compositor only:
# UNJUDGED without its binary, FAIL on main.
part rest-pictures 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry restPictures.tsx --css app.css --out dist/restPictures.mjs); }
run() { timeout 200 python3 packages/components/test/rest_pictures.py; }

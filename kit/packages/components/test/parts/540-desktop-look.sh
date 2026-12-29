# The desktop as a person sees it, in pictures (T810): our compositor with the wallpaper it draws
# itself, the desktop's one program (desktop/apps/shell: the menu bar), the windows' painter and an app's
# window, light and dark, at scale 1 and 2; the pictures go with the job's logs (desktop-look/).
# UNJUDGED without the compositor's binary, FAIL on main.
part desktop-look 2
build() { (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 180 python3 packages/components/test/desktop_look.py; }

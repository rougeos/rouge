# A window's first presentation waits for its first content: an app that says it is loading
# (`<Window isLoading>`) is shown with its content, or at the bound; one that does not say is
# shown at its first commit, as before; a shown window stays shown (T590). FAIL on main.
part first-content 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstContent.tsx --css app.css --out dist/firstContent.mjs); }
run() { timeout 300 python3 packages/components/test/first_content.py; }

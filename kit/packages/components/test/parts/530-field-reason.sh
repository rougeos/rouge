# Why a value is refused, in a form (T1900): the reason under the field that has the keyboard, the red
# border alone on the others, and what an assistive client reads and is told.
part field-reason 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry fieldReason.tsx --css app.css --out dist/fieldReason.mjs); }
run() { timeout 240 python3 packages/components/test/field_reason.py; }

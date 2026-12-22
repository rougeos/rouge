# Every kind of list lands an added, removed or moved row in one frame, at rest and gliding (T044).
part lists 2
run() { timeout 600 python3 packages/components/test/lists.py; }

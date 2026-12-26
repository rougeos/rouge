# The pointer's shape on our compositor: every cursor-* kind, inherited, changed at rest, kept
# through a drag (T100). UNJUDGED without the compositor's binary, FAIL on main.
part cursor-shapes 2
run() { timeout 240 python3 packages/components/test/cursor_shapes.py; }

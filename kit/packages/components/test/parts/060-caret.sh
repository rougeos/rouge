part caret 4
run() {
  local failed=0
  timeout 300 python3 packages/components/test/caret_height.py || failed=$((failed + $?))
  # The lines of a text area between the whole scales, where a row of a selection was bare (T909).
  timeout 200 python3 packages/components/test/caret_height.py --between || failed=$((failed + $?))
  # A text area's selection over several lines: one shape, out to the text's edges (T207).
  timeout 300 python3 packages/components/test/selection_shape.py || failed=$((failed + $?))
  return "$failed"
}

# Runs inside a text: links pressed and focused with real input, the accessibility tree, a refused
# run's warning (T169).
part inline-text 3
run() { timeout 300 python3 packages/components/test/inline_text.py; }

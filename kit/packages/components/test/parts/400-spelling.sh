# Spell checking: a prose field marks a misspelled word and only it; a password, a search field,
# a token field and a field turned off mark none; turned off and on again (T317).
part spelling 3
run() { timeout 300 python3 packages/components/test/spelling.py; }

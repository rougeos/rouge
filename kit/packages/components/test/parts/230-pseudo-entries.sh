# Every canvas entry of the library and of the Tasks app in the pseudo-language: no word the library
# writes by itself is left in English (T170).
part pseudo-entries 4
run() { timeout 900 python3 packages/components/test/pseudo_entries.py; }

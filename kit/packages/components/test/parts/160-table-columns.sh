# A table's pressed header and its resizable columns, with real pointer input (T191).
part table-columns 3
run() { timeout 300 python3 packages/components/test/table_columns.py; }

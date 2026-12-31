# A window's smallest size: a window asking for less than kit's default opens as asked and is not
# made smaller; one asking for more stops at the default; a declared minSize holds (T350).
part min-size 10
run() { timeout 300 python3 packages/components/test/window_min_size.py; }

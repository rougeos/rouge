#!/bin/bash
# T1844, never to land: the check of GTK 3's lists on this processor type: as it is, then with a program that is wrong.
set -uo pipefail
uname -m; rpm -q gtk3; O=/src/build/t1844; mkdir -p "$O"; cd /src/desktop/portal; S=src/bin/rouge-gtk-style.rs; cp $S "$O/kept.rs"
cargo build --locked --profile checked 2>&1 | tail -1; cargo test --locked --profile checked --bin rouge-gtk-style 2>&1 | grep "test result"; cargo clippy --locked --release --all-targets -- -D warnings 2>&1 | tail -1
python3 -I test/lists.py --program target/checked/rouge-gtk-style; good=$?; echo "exit $good, wanted 0"
red=0
for kind in none wide; do
  if [ $kind = none ]; then sed -i -e 's|^const LISTS|#[allow(dead_code)] const LISTS|' -e 's/RAISED, LISTS, FIREFOX\]),/RAISED, FIREFOX]),/' $S; else sed -i 's/"combobox button cellview/"combobox cellview/' $S; fi
  cargo build --locked --profile checked --target-dir "$O/$kind" 2>&1 | tail -1; echo "--- a program that is wrong: $kind"
  python3 -I test/lists.py --program "$O/$kind/checked/rouge-gtk-style" | grep -E "^FAIL|failed|passed" | cut -c1-160; [ "${PIPESTATUS[0]}" = 1 ] || red=1; cp "$O/kept.rs" $S
done
echo "wrong ones seen: $([ $red = 0 ] && echo yes || echo NO)"; exit $((good + red))

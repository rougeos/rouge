#!/bin/bash
# T2534, a trial that never lands: the portal's unit tests and clippy, and the two faults of the accent. From kit/.
set -uo pipefail
cd ../desktop/portal; bad=0; O=$(mktemp -d)
cargo test --locked --profile checked >"$O/test.log" 2>&1 || bad=1
grep -E "^test result|panicked|^error" "$O/test.log"
cargo clippy --locked --release --all-targets -- -D warnings >"$O/clippy.log" 2>&1 || bad=1
grep -E "^error" -A 12 "$O/clippy.log" | head -40; tail -1 "$O/clippy.log"
[ $bad = 0 ] || { echo "ENDED bad=1: the clean build is not clean, no fault is run"; exit 1; }
fault() { # its name, what is there, what is put
  cp src/kde.rs "$O/kept"; python3 -c 'import sys; p,a,b=sys.argv[1:]; s=open(p).read(); assert s.count(a)==1; open(p,"w").write(s.replace(a,b))' src/kde.rs "$2" "$3" || { echo "NOT PUT $1"; bad=1; return; }
  cargo test --locked --profile checked --lib >"$O/fault.log" 2>&1
  if grep -q "every_word_can_be_read.*FAILED" "$O/fault.log"; then echo "RED $1: $(grep -m1 -A3 'too faint' "$O/fault.log" | cut -c1-200 | tr '\n' ' ')"; else echo "NOT CAUGHT $1"; bad=1; tail -20 "$O/fault.log"; fi
  cp "$O/kept" src/kde.rs
}
fault "the accent on the accent" '{ words } else { ink };' '{ words } else if is_selection { accent } else { ink };'
fault "links whatever their contrast" 'contrast(solid(words), solid(under)) >= READS' 'contrast(solid(words), solid(under)) >= 1.0'
echo "ENDED bad=$bad"; exit $bad

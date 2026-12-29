#!/bin/bash
# T2534, a trial that never lands: the portal's units, clippy, its checks, and the faults put back. From kit/.
set -uo pipefail
export XDG_RUNTIME_DIR=/run/user/$(id -u); cd ../desktop/portal; bad=0; O=$(mktemp -d)
run() { # its name, a command
  if bash -c "$2" >"$O/check.log" 2>&1; then echo "OK $1"; else echo "BAD $1"; bad=1; grep -E "^error|^FAIL|panicked|left:|right:" -A 4 "$O/check.log" | head -40 | cut -c1-300; tail -15 "$O/check.log" | cut -c1-300; fi
  grep -E "^test result|^(all passed|[0-9]+ failed)" "$O/check.log" | cut -c1-160
  grep -c "^ *PASS\|^ *OK" "$O/check.log" | sed 's/^/  passed lines: /'
}
run "build" "cargo build --locked --profile checked"
run "unit tests" "cargo test --locked --profile checked"
run "clippy" "cargo clippy --locked --release --all-targets -- -D warnings"
run "the check with the real front end" "python3 -I test/check.py --program target/checked/rouge-portal"
run "the style unit" "python3 -I test/style.py --program target/checked/rouge-gtk-style"
[ $bad = 0 ] || { echo "ENDED bad=1: not clean, no fault is run"; exit 1; }
fault() { # its name, a file, what is there, what is put, the command, words that the red output must hold
  cp "$2" "$O/kept"
  python3 -c 'import sys; p,a,b=sys.argv[1:]; s=open(p).read(); assert s.count(a)==1,s.count(a); open(p,"w").write(s.replace(a,b))' "$2" "$3" "$4" || { echo "NOT PUT $1"; bad=1; return; }
  bash -c "$5" >"$O/fault.log" 2>&1
  if grep -E "$6" "$O/fault.log" >"$O/hit"; then echo "RED $1: $(head -3 "$O/hit" | cut -c1-200 | tr '\n' ' ')"; else echo "NOT CAUGHT $1"; bad=1; tail -20 "$O/fault.log" | cut -c1-250; fi
  cp "$O/kept" "$2"
}
T="cargo test --locked --profile checked"
C="cargo build --locked --profile checked && python3 -I test/check.py --program target/checked/rouge-portal --only asked --no-front-end"
fault "KDE's names always answered (units)" src/settings.rs 'is_kde_written || !setting' 'true || !setting' "$T --bin rouge-portal" "kde_s_names_are_there_only.*FAILED|told what is not|step [0-9]"
fault "KDE's names always answered (check)" src/settings.rs 'is_kde_written || !setting' 'true || !setting' "$C" "^ *FAIL"
fault "our folder may be a link" src/store.rs 'look.symlink_metadata().is_ok_and(|found| found.is_dir()) && ' '' "$T --bin rouge-portal" "a folder that is a link"
fault "any text counts" src/store.rs 'found.as_deref() == Some(text.as_bytes())' 'found.is_some()' "$T --bin rouge-portal" "old look|one byte more"
fault "a deletion is not watched" src/store.rs ' | inotify::WatchFlags::DELETE | inotify::WatchFlags::ATTRIB' ' | inotify::WatchFlags::ATTRIB' "$T --bin rouge-portal" "deleted"
run "the clean build after the faults" "cargo build --locked --profile checked"
echo "ENDED bad=$bad"; exit $bad

set -o pipefail
rc=0
fault() { # name, file, old, new, the line that must be red, then the command
  local name=$1 file=$2 old=$3 new=$4 line=$5; shift 5
  python3 - "$file" "$old" "$new" <<'PY' || { echo "FAULT $name: could not be put in"; rc=1; return; }
import sys
path, old, new = sys.argv[1:]
text = open(path).read()
assert text.count(old) == 1, text.count(old)
open(path, "w").write(text.replace(old, new))
PY
  "$@" > /tmp/fault.log 2>&1
  local status=$?
  git checkout -q -- "$file"
  echo "== FAULT $name: the command ended with $status"
  grep -E "^FAIL|failed|panicked|^error" /tmp/fault.log | head -12
  if [ $status != 0 ] && grep -E "FAIL|FAILED|panicked" /tmp/fault.log | grep -qF -- "$line"; then echo "FAULT $name: SEEN RED"; else echo "FAULT $name: NOT SEEN"; tail -30 /tmp/fault.log; rc=1; fi
}
compositor() { (cd ../desktop/compositor && cargo build --locked --profile checked --features test-hooks --bins --examples && python3 -I test/headless-check.py --renderer pixman --target target/checked --only press_asked); }
portal() { (cd ../desktop/portal && cargo build --locked --profile checked && python3 -I test/links.py --program target/checked/rouge-portal --no-front-end); }
unit() { (cd ../desktop/compositor && cargo test --locked --profile checked --features test-hooks --bins a_service_is_told); }
A=../desktop/compositor/src/activation.rs
L=../desktop/portal/src/links.rs
echo "== clean"
compositor > /tmp/clean.log 2>&1; echo "compositor step: $?"; grep -E "^(PASS|FAIL)" /tmp/clean.log | tail -16
portal > /tmp/clean.log 2>&1; echo "portal check: $?"; grep -E "^(PASS|FAIL)|passed|failed" /tmp/clean.log | tail -45
fault "no press asked for (compositor)" $A 'true => self.activation.presses.ask(is_apps, now, self.activation.life),' 'true => { let _ = &is_apps; Ok(self.activation.presses.number()) }' "with no press of the person's since the app opened" compositor
fault "the same press twice (compositor)" $A 'if is_asked {' 'if is_asked && false {' "the same press is told once" compositor
fault "the same press twice (unit)" $A 'if is_asked {' 'if is_asked && false {' "a_service_is_told" unit
fault "another app's press counts (compositor)" $A 'let p = self.last.as_ref().filter(|p| p.to.as_ref().is_some_and(&is_it)).ok_or(Refusal::NotItsPress)?;' 'let _ = &is_it; let p = self.last.as_ref().filter(|p| p.to.is_some()).ok_or(Refusal::NotItsPress)?;' "a press in one app is not another's" compositor
fault "no press asked for (portal)" $L 'match tokio::time::timeout(PRESS_WITHIN, press::ask(&bus, &app)).await {' 'match tokio::time::timeout(PRESS_WITHIN, async { let _ = (&bus, &app); std::io::Result::Ok(Some(String::from("made-up"))) }).await {' "without another press: canceled" portal
fault "files and mail let through" $L 'let is_web = matches!(options.get("content_type"), Some(Value::Str(kind)) if WEB_LINKS.contains(&kind.as_str()));' 'let is_web = true || WEB_LINKS.is_empty();' "a mail link: canceled" portal
fault "the address in the log" $L 'let path = handle.to_string();' 'let path = handle.to_string(); say(format_args!("{:?}", options.get("uri")));' "nothing of an address is in the log" portal
punit() { (cd ../desktop/portal && cargo test --locked --profile checked another_front_end); }
W=../desktop/compositor/src/awake.rs
Y=../desktop/portal/src/ways.rs
fault "a unit's name counts" $A '.is_some_and(|c| crate::awake::is_flatpak_app(c, app)))' '.and_then(crate::awake::id_of) == Some(app))' "its unit named like the app" compositor
fault "any sandbox counts" $W 'app.engine.as_deref() == Some(crate::translate::FLATPAK) && ' '' "nor one in another maker's sandbox" compositor
fault "no quiet after a question without a press" $L '
            && self.unpressed.get(app).is_none_or(|since| since.elapsed() >= UNPRESSED_FOR);' ';' "an app that asks without a press over and over" portal
fault "the gate cleared late" $Y 'links.clear();' '' "another_front_end" punit
fault "no front end and no sender match" $L 'let front_end = front_end?;
        if message.message_type() != Type::MethodCall || header.sender().is_none_or(|sender| sender.as_str() != front_end) {' 'if message.message_type() != Type::MethodCall || header.sender().map(|sender| sender.as_str()) != front_end {' "another_front_end" punit
echo "faults job: rc=$rc"
exit $rc

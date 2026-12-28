#!/bin/bash
# Inside the TEST image, as root, on a machine with a TPM (integrity test
# MS2, task T260 stage 4): the hook through which a hardware variant brings
# its keeper of the machine's secret, proven with a test keeper put in
# place at run time, exactly where a variant's element would install it:
#   /usr/libexec/rouge/variants/hooktest/machine-secret
#   /usr/lib/rouge/variants/hooktest/machine-secret.conf
# Both folders are copied to /run (memory, root's) and bind-mounted over
# /usr's for this test only; they are gone at the next start. No image
# carries this keeper, and nothing on the disk turns it on: the variant is
# in /usr, as a real one is. Prints "result NAME yes|no".
#
#   keeper-hook-guest.sh
set -u
MS=/usr/libexec/rouge/machine-secret
M=/var/lib/rouge/machine
I=$M/machine.area
MAKER=$M/machine.area.keeper
K=/run/keeper-hook

result() { echo "result $1 $2"; }
judge() { if "$@"; then echo yes; else echo no; fi; }
must() { "$@" || { echo "== set-up step failed: $*"; result setup no; exit 1; }; }
area_open() { mountpoint -q /var/lib/rouge/area && echo open || echo closed; }
# The services that keep files in the area are stopped first: the accounts, the
# network's two, for its saved networks and who saved them (T897, T2344), and
# Bluetooth's two, for the paired devices (T896, T2252). Who holds the area is printed
# before that and after, so that another holder is seen and not hidden.
holders() { echo "== who holds the area, $1:"; python3 -I /run/area-holders.py 2>&1; }
stop_all() {
    [ -n "${seen:-}" ] || { seen=1; holders "with every service running"; }
    # rouge-bluetooth asks for BlueZ again as soon as that is gone, and BlueZ,
    # started again, holds the area.
    systemctl stop NetworkManager.service rouge-network.socket rouge-network.service rouge-accounts.service \
        rouge-bluetooth.socket rouge-bluetooth.service bluetooth.service || return 1
    holders "with these services stopped"
    systemctl stop rouge-machine-area.service && [ ! -e /dev/mapper/rouge-machine-area ]
}
# The journal has the last line of a program that just ended only once it was
# asked to write down what it has received.
unit_log() { journalctl --sync; journalctl -o cat --no-pager -u rouge-machine-area.service --since "@$1"; }
journal() { unit_log "$1" | grep 'rouge-machine-area:'; }
usec() { systemctl show -P "$2" "$1"; }
slots() { cryptsetup luksDump "$I" | sed -n '/^Keyslots:/,/^Tokens:/p' | grep -E '^  [0-9]+: '; }
# A fresh second for --since, so that no line of the step before is read.
mark() { sleep 1.1; t=$(date +%s); }
start_area() { mark; systemctl reset-failed rouge-machine-area.service; systemctl start rouge-machine-area.service; }

for i in $(seq 60); do [ "$(systemctl show -P ActiveState rouge-machine-area.service)" = active ] && break; sleep 1; done
echo "== before: keeper $("$MS" probe), maker $(cat "$MAKER" 2>&1), area $(area_open)"
must [ "$(cat "$MAKER" 2>/dev/null)" = tpm2 ]
# A marker inside the area made by tpm2: still there at the end.
must sh -c 'echo ms2 > /var/lib/rouge/area/shared/ms2-tpm2-marker'

# The test keeper: file-backed like none (a key in its state folder), and
# slow: its probe takes 2 s, so that the order of the units is tested with
# a late answer.
must mkdir -p "$K"
must cp -a /usr/lib/rouge "$K/lib"
must cp -a /usr/libexec/rouge "$K/libexec"
must mkdir -p "$K/lib/variants/hooktest" "$K/libexec/variants/hooktest"
cat > "$K/libexec/variants/hooktest/machine-secret" <<'EOF'
#!/usr/bin/python3 -I
# A TEST keeper for integrity test MS2 only: not a real keeper.
import hashlib, hmac, os, sys, time
s = os.environ["ROUGE_KEEPER_STATE"]
k = os.path.join(s, "key")
a = sys.argv[1:]
if a[:1] == ["probe"]:
    time.sleep(2)
    if os.path.exists("/run/keeper-hook/broken"):  # set by this test only, in memory
        print("hooktest: here but broken (the test asked)", file=sys.stderr)
        sys.exit(2)
    print("hooktest")
elif a[:1] == ["derive"] and len(a) == 2:
    try:
        os.unlink("/run/keeper-hook/derive-fails-once")  # set by this test only
        print("hooktest: no key this once (the test asked)", file=sys.stderr)
        sys.exit(2)
    except FileNotFoundError:
        pass
    if not os.path.exists(k):
        fd = os.open(k + ".new", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        os.write(fd, os.urandom(32)); os.fsync(fd); os.close(fd)
        os.rename(k + ".new", k)
    os.write(1, hmac.new(open(k, "rb").read(), a[1].encode(), hashlib.sha256).digest())
elif a == ["describe"]:
    if os.path.exists("/run/keeper-hook/describe-fails"):  # set by this test only
        sys.exit(2)
    print("machine-bound=no\nboot-state=none\nwarning=a test keeper of integrity test MS2")
else:
    sys.exit(2)
EOF
must chmod 0755 "$K/libexec/variants/hooktest/machine-secret"
must sh -c "echo /usr/libexec/rouge/variants/hooktest/machine-secret > $K/lib/variants/hooktest/machine-secret.conf"
must stop_all
must mount --bind "$K/lib" /usr/lib/rouge
must mount --bind "$K/libexec" /usr/libexec/rouge
p=$("$MS" probe); echo "== with the hook: probe says $p"
result variant-keeper-first "$(judge [ "$p" = hooktest ])"

# The area made by tpm2 does not open with another keeper, and says so.
start_area
J=$(journal "$t"); echo "$J"
result other-makers-area-named "$(judge eval '[ "$(area_open)" = closed ] && grep -q "made by tpm2; hooktest answers now" <<<"$J"')"

# Moved aside: a new area, made with the variant's keeper; the account
# service, started at the same moment, goes active only after the area.
must mv "$I" "$I.tpm2"; must mv "$MAKER" "$MAKER.tpm2"
mark; systemctl reset-failed rouge-machine-area.service
systemctl start rouge-accounts.service
J=$(journal "$t"); echo "$J"
a_done=$(usec rouge-machine-area.service ExecMainExitTimestampMonotonic)
s_up=$(usec rouge-accounts.service ExecMainStartTimestampMonotonic)
echo "== area's start finished at ${a_done} us, accounts' main process started at ${s_up} us; maker $(cat "$MAKER" 2>&1)"
result made-with-variant-keeper "$(judge eval '[ "$(area_open)" = open ] && [ "$(cat "$MAKER")" = hooktest ] && grep -qx "rouge-machine-area: keeper: hooktest" <<<"$J" && grep -q "keeper: backend=hooktest" <<<"$J" && [ -s '"$M"'/keeper/hooktest/key ]')"
result order-holds "$(judge eval '[ "$(systemctl is-active rouge-accounts.service)" = active ] && [ "$a_done" -gt 0 ] && [ "$s_up" -gt "$a_done" ]')"

# The area made by the variant's keeper opens again, with what was
# written in it.
must sh -c 'echo ms2 > /var/lib/rouge/area/shared/ms2-variant-marker'
must stop_all
start_area
J=$(journal "$t"); echo "$J"
result variant-area-reopens "$(judge eval '[ "$(area_open)" = open ] && [ "$(cat /var/lib/rouge/area/shared/ms2-variant-marker)" = ms2 ] && grep -qx "rouge-machine-area: keeper: hooktest" <<<"$J"')"

# A keeper that answered its probe and then gives no key is broken: the
# start stops with that reason, the key slots are the same before and
# after, and the area is not called one the key "does not open".
must stop_all
before=$(slots)
must touch "$K/derive-fails-once"
start_area
J=$(journal "$t"); echo "$J"
echo "== slots before: ${before}; after: $(slots)"
result no-key-stops-unchanged "$(judge eval '[ "$(area_open)" = closed ] && [ "$(slots)" = "$before" ] && grep -q "the keeper is broken; the start stops and the area is left as it is" <<<"$J" && ! grep -q "does not open" <<<"$J"')"
rm -f "$K/derive-fails-once"

# A keeper whose describe fails is broken too: the start stops.
must touch "$K/describe-fails"
start_area
J=$(journal "$t"); echo "$J"
result describe-failure-stops "$(judge eval '[ "$(area_open)" = closed ] && grep -q "did not describe itself" <<<"$J"')"
must rm -f "$K/describe-fails"

# The variant's keeper here but broken (probe 2), with a TPM present: the
# start stops; tpm2 is not asked.
must stop_all
must touch "$K/broken"
start_area
J=$(unit_log "$t"); echo "$J"
result broken-variant-keeper-stops "$(judge eval '[ "$(area_open)" = closed ] && grep -q "hooktest probe: exit 2; the next keeper in the list is not tried" <<<"$J" && ! grep -q "keeper: tpm2" <<<"$J"')"
must rm -f "$K/broken"

# Back: the hook removed, the area made by tpm2 in place, tpm2 again. Its
# maker's name is missing (as for an area from before stage 3), so it is
# recorded at this start; a link planted at the temporary name, to a file
# elsewhere (a canary, in memory as /etc is), is not written through.
must stop_all
must umount /usr/libexec/rouge; must umount /usr/lib/rouge
must rm -f "$I" "$MAKER"; must rm -rf "$M/keeper/hooktest"
must mv "$I.tpm2" "$I"; must rm -f "$MAKER.tpm2"
must sh -c "echo canary > $K/canary"
must ln -s "$K/canary" "$MAKER.new"
mark; systemctl reset-failed rouge-machine-area.service
systemctl start rouge-machine-area.service rouge-accounts.service
J=$(journal "$t"); echo "$J"
echo "== canary: $(cat "$K/canary"); maker: $(cat "$MAKER" 2>&1); left at .new: $(ls -l "$MAKER.new" 2>&1)"
result back-to-tpm2 "$(judge eval '[ "$(area_open)" = open ] && grep -qx "rouge-machine-area: keeper: tpm2" <<<"$J" && [ "$(cat /var/lib/rouge/area/shared/ms2-tpm2-marker)" = ms2 ]')"
result maker-link-not-followed "$(judge eval '[ "$(cat "$K/canary")" = canary ] && [ "$(cat "$MAKER")" = tpm2 ] && [ ! -L "$MAKER" ]')"
rm -f /var/lib/rouge/area/shared/ms2-tpm2-marker
rm -rf "$K"

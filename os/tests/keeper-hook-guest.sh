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
stop_all() { systemctl stop rouge-accounts.service rouge-machine-area.service && [ ! -e /dev/mapper/rouge-machine-area ]; }
journal() { journalctl -o cat --no-pager -u rouge-machine-area.service --since "@$1" | grep 'rouge-machine-area:'; }
usec() { systemctl show -P "$2" "$1"; }

for i in $(seq 60); do [ "$(systemctl show -P ActiveState rouge-machine-area.service)" = active ] && break; sleep 1; done
echo "== before: keeper $("$MS" probe), maker $(cat "$MAKER" 2>&1), area $(area_open)"
must [ "$(cat "$MAKER" 2>/dev/null)" = tpm2 ]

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
    if not os.path.exists(k):
        fd = os.open(k + ".new", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        os.write(fd, os.urandom(32)); os.fsync(fd); os.close(fd)
        os.rename(k + ".new", k)
    os.write(1, hmac.new(open(k, "rb").read(), a[1].encode(), hashlib.sha256).digest())
elif a == ["describe"]:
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
t=$(date +%s); systemctl reset-failed rouge-machine-area.service; systemctl start rouge-machine-area.service
J=$(journal "$t"); echo "$J"
result other-makers-area-named "$(judge eval '[ "$(area_open)" = closed ] && grep -q "made by tpm2; hooktest answers now" <<<"$J"')"

# Moved aside: a new area, made with the variant's keeper; the account
# service, started at the same moment, goes active only after the area.
must mv "$I" "$I.tpm2"; must mv "$MAKER" "$MAKER.tpm2"
t=$(date +%s); systemctl reset-failed rouge-machine-area.service
systemctl start rouge-accounts.service
J=$(journal "$t"); echo "$J"
a_done=$(usec rouge-machine-area.service ExecMainExitTimestampMonotonic)
s_up=$(usec rouge-accounts.service ActiveEnterTimestampMonotonic)
echo "== area finished at ${a_done} us, accounts active at ${s_up} us; maker $(cat "$MAKER" 2>&1)"
result made-with-variant-keeper "$(judge eval '[ "$(area_open)" = open ] && [ "$(cat "$MAKER")" = hooktest ] && grep -qx "rouge-machine-area: keeper: hooktest" <<<"$J" && grep -q "keeper: backend=hooktest" <<<"$J" && [ -s '"$M"'/keeper/hooktest/key ]')"
result order-holds "$(judge eval '[ "$(systemctl is-active rouge-accounts.service)" = active ] && [ "$a_done" -gt 0 ] && [ "$s_up" -gt "$a_done" ]')"

# The variant's keeper here but broken (probe 2), with a TPM present: the
# start stops; tpm2 is not asked.
must stop_all
must touch "$K/broken"
t=$(date +%s); systemctl reset-failed rouge-machine-area.service; systemctl start rouge-machine-area.service
J=$(journalctl -o cat --no-pager -u rouge-machine-area.service --since "@$t"); echo "$J"
result broken-variant-keeper-stops "$(judge eval '[ "$(area_open)" = closed ] && grep -q "hooktest probe: exit 2; the next keeper in the list is not tried" <<<"$J" && ! grep -q "keeper: tpm2" <<<"$J"')"
must rm -f "$K/broken"

# Back: the hook removed, the area made by tpm2 in place, tpm2 again.
must stop_all
must umount /usr/libexec/rouge; must umount /usr/lib/rouge
must rm -f "$I" "$MAKER"; must rm -rf "$M/keeper/hooktest"
must mv "$I.tpm2" "$I"; must mv "$MAKER.tpm2" "$MAKER"
t=$(date +%s); systemctl reset-failed rouge-machine-area.service
systemctl start rouge-machine-area.service rouge-accounts.service
J=$(journal "$t"); echo "$J"
result back-to-tpm2 "$(judge eval '[ "$(area_open)" = open ] && grep -qx "rouge-machine-area: keeper: tpm2" <<<"$J"')"
rm -rf "$K"

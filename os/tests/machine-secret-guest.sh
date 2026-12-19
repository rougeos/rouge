#!/bin/bash
# Inside the TEST image, as root, on a machine with a TPM (integrity test
# MS1, task T260): the machine area through machine-secret, and its
# migration from an area made before machine-secret, from each state a cut
# start can leave. Prints "result NAME yes|no" lines and the evidence.
#
#   machine-secret-guest.sh
#
# The states (os/files/machine-area/rouge-machine-area): A slot 0 only (an
# area made before machine-secret), B slots 0 and 1 (the new key added; the
# old one kept, so that the previous image still opens the area), C slot 1
# only (an area made by this image). Each is made from the running area with
# the keys machine-secret gives, then the real unit is started on it.
set -u
I=/var/lib/rouge/machine/machine.area
MS=/usr/libexec/rouge/machine-secret
MARK=/var/lib/rouge/area/shared/rouge-ms1-marker

slots() { cryptsetup luksDump "$I" | sed -n '/^Keyslots:/,/^Tokens:/p' | grep -E '^  [0-9]+: ' | awk '{printf "%s", $1}'; echo; }
result() { echo "result $1 $2"; }
area_open() { mountpoint -q /var/lib/rouge/area && echo open || echo closed; }
stop_area() { systemctl stop rouge-accounts.service rouge-machine-area.service; }
start_area() { systemctl reset-failed rouge-machine-area.service 2>/dev/null; systemctl start rouge-machine-area.service; }
# What the previous image does: open slot 0 with the old key.
old_opens() { cryptsetup open --test-passphrase --type luks2 --key-file <("$MS" legacy-key machine-area-v1) \
    --keyfile-size 64 --key-slot 0 --disable-external-tokens "$I"; }
journal() { journalctl -o cat --no-pager -u rouge-machine-area.service --since "@$1" | grep 'rouge-machine-area:'; }
# The keys, only through pipes; the old one with slot 1 as the key that
# authorizes, the new one with slot 0.
add_old() { cryptsetup luksAddKey --key-file <("$MS" key machine-area) --keyfile-size 32 --new-keyfile-size 64 \
    --new-key-slot 0 --pbkdf pbkdf2 --pbkdf-force-iterations 1000 "$I" <("$MS" legacy-key machine-area-v1); }
kill_new() { cryptsetup luksKillSlot --key-file <("$MS" legacy-key machine-area-v1) --keyfile-size 64 "$I" 1; }

echo "== probe: $("$MS" probe)"
echo "== describe:"; "$MS" describe
echo "== a fresh area: slots $(slots), $(area_open)"
[ "$(slots)" = "1:" ] && [ "$(area_open)" = open ]; result fresh-slot1-only $([ $? = 0 ] && echo yes || echo no)
echo ms1 > "$MARK"; sync

# State A, with a trace of every process's command line and environment
# while the unit migrates it.
stop_area; add_old; kill_new
echo "== state A: slots $(slots)"
K=$("$MS" key machine-area | od -An -tx1 | tr -d ' \n'); L=$("$MS" legacy-key machine-area-v1 | cat)
rm -f /run/ms1-stop
python3 -I - "$K,$L" /run/ms1-stop > /run/ms1-sampled.txt <<'EOF' &
import os, sys
ks = sys.argv[1].split(",")
keys = [bytes.fromhex(ks[0]), ks[0].encode(), ks[1].encode(), bytes.fromhex(ks[1])]
seen, hits, n, me = set(), [], 0, str(os.getpid())
while not os.path.exists(sys.argv[2]):
    n += 1
    for pid in os.listdir("/proc"):
        if not pid.isdigit() or pid == me:
            continue
        try:
            cl = open(f"/proc/{pid}/cmdline", "rb").read()
            env = open(f"/proc/{pid}/environ", "rb").read()
        except OSError:
            continue
        line = cl.replace(b"\0", b" ").decode(errors="replace").strip()
        if any(w in line for w in ("cryptsetup", "machine-secret", "tpm2_")):
            seen.add(line)
        if any(k in cl or k in env for k in keys):
            hits.append(line)
print(f"passes over /proc: {n}")
for l in sorted(seen):
    print("   ", l)
print("held a key:", len(hits))
EOF
sleep 1
t=$(date +%s)
start_area
touch /run/ms1-stop; wait
cat /run/ms1-sampled.txt
journal "$t"
leaks=$(grep -c -e "$K" -e "$L" <(journalctl -b -o cat --no-pager) /run/ms1-sampled.txt 2>/dev/null | awk -F: '{s += $NF} END {print s + 0}')
echo "== after A: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1); keys in the journal or the sample: $leaks"
old_opens; echo "== the previous image's key still opens slot 0: exit $?"
old_opens; result previous-image-still-opens $([ $? = 0 ] && echo yes || echo no)
[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ] \
    && grep -q '^held a key: 0$' /run/ms1-sampled.txt && grep -q 'cryptsetup luksAddKey' /run/ms1-sampled.txt && [ "$leaks" = 0 ]
result migrated-from-A $([ $? = 0 ] && echo yes || echo no)

# State B, the resting state: opened with the new key, nothing changed.
stop_area
echo "== state B: slots $(slots)"
t=$(date +%s); start_area; journal "$t"
echo "== after B: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1)"
[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ] && old_opens
result migrated-from-B $([ $? = 0 ] && echo yes || echo no)

# A failure on the way: state A with slot 1 taken by a key that is not
# ours, so the new key cannot be added. The area must open on its old key
# and keep it.
stop_area; kill_new
cryptsetup luksAddKey --key-file <("$MS" legacy-key machine-area-v1) --keyfile-size 64 --new-key-slot 1 \
    --pbkdf pbkdf2 --pbkdf-force-iterations 1000 "$I" <(head -c 32 /dev/urandom)
echo "== state A with a foreign slot 1: slots $(slots)"
t=$(date +%s); start_area; journal "$t"
echo "== after: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1)"
[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ]
result failed-add-keeps-old $([ $? = 0 ] && echo yes || echo no)

# Back to B for whatever follows: the foreign slot removed, then migrated.
stop_area
cryptsetup luksKillSlot --key-file <("$MS" legacy-key machine-area-v1) --keyfile-size 64 "$I" 1
start_area
systemctl start rouge-accounts.service
echo "== end: slots $(slots), $(area_open), accounts $(systemctl is-active rouge-accounts.service)"

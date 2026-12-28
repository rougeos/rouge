#!/bin/bash
# Inside the TEST image, as root, on a machine with a TPM (integrity test
# MS1, task T260): the machine area through machine-secret, and its
# migration from an area made before machine-secret. Prints "result NAME
# yes|no" lines and the evidence.
#
#   machine-secret-guest.sh
#
# The states (os/files/machine-area/rouge-machine-area): A slot 0 only (an
# area made before machine-secret), B slots 0 and 1 (the new key added, the
# old one kept so that the previous image still opens the area: the resting
# state), C slot 1 only (an area made by this image). Each case is made from
# the running area, every set-up step checked and the slots before it
# compared exactly, then the real unit is started on it. A set-up step that
# fails ends the script with "result setup no": a case is never judged on a
# state it did not build.
set -u
I=/var/lib/rouge/machine/machine.area
MS=/usr/libexec/rouge/machine-secret
MARK=/var/lib/rouge/area/shared/rouge-ms1-marker

result() { echo "result $1 $2"; }
judge() { if "$@"; then echo yes; else echo no; fi; }
must() { "$@" || { echo "== set-up step failed: $*"; result setup no; exit 1; }; }
slots() { cryptsetup luksDump "$I" | sed -n '/^Keyslots:/,/^Tokens:/p' | grep -E '^  [0-9]+: ' | awk '{printf "%s", $1}'; echo; }
is_slots() { [ "$(slots)" = "$1" ] || { echo "== slots are $(slots), not $1"; return 1; }; }
area_open() { mountpoint -q /var/lib/rouge/area && echo open || echo closed; }
# The services that keep files in the area are stopped first: the accounts, the
# network's two, for its saved networks and who saved them (T897, T2344), and
# Bluetooth's two, for the paired devices (T896, T2252). Who holds the area is printed
# before that and after, so that another holder is seen and not hidden.
holders() { echo "== who holds the area, $1:"; python3 -I /run/area-holders.py 2>&1; }
stop_area() {
    [ -n "${seen:-}" ] || { seen=1; holders "with every service running"; }
    # rouge-bluetooth asks for BlueZ again as soon as that is gone, and BlueZ,
    # started again, holds the area.
    systemctl stop NetworkManager.service rouge-network.socket rouge-network.service rouge-accounts.service \
        rouge-bluetooth.socket rouge-bluetooth.service bluetooth.service || return 1
    holders "with these services stopped"
    systemctl stop rouge-machine-area.service && [ ! -e /dev/mapper/rouge-machine-area ]
}
start_area() { systemctl reset-failed rouge-machine-area.service 2>/dev/null; systemctl start rouge-machine-area.service; }
journal() { journalctl -o cat --no-pager -u rouge-machine-area.service --since "@$1" | grep 'rouge-machine-area:'; }

# The key from before machine-secret, made the way that code made it
# (os/files/machine-area/rouge-machine-area on main before T260, derive_key
# and open_area): tpm2_hmac --hex into a file, and the file given to
# cryptsetup whole, without a size. Copied here so that the old bytes stay
# tested after main itself has moved on. A test's key on a test disk, in a
# root-only folder in memory, removed at the end.
OLD=$(mktemp -d -p /run ms1-old.XXXXXX)
trap 'rm -rf "$OLD"' EXIT
old_key_file() {
    export TPM2TOOLS_TCTI=device:/dev/tpmrm0
    tpm2_createprimary -Q -C o -G hmac -g sha256 \
        -a 'fixedtpm|fixedparent|sensitivedataorigin|userwithauth|sign|noda' -c "$OLD/key.ctx" &&
    printf 'rouge machine-area v1' > "$OLD/label" &&
    ( umask 077; tpm2_hmac -c "$OLD/key.ctx" -g sha256 --hex "$OLD/label" > "$OLD/key" ) &&
    { tpm2_flushcontext "$OLD/key.ctx" 2>/dev/null || true; } &&
    [ "$(wc -c < "$OLD/key")" -ge 64 ]
}
# Slot 0 with the old key file (the new key, from machine-secret through a
# pipe, authorises); slot 1 removed with the old key file.
add_old() { cryptsetup luksAddKey --key-file <("$MS" key machine-area) --keyfile-size 32 --new-key-slot 0 \
    --pbkdf pbkdf2 --pbkdf-force-iterations 1000 "$I" "$OLD/key"; }
kill_new() { cryptsetup luksKillSlot --key-file "$OLD/key" "$I" 1; }
# What the previous image does: open slot 0 with its key file.
old_opens() { cryptsetup open --test-passphrase --type luks2 --key-file "$OLD/key" --key-slot 0 \
    --disable-external-tokens "$I"; }
new_opens() { cryptsetup open --test-passphrase --type luks2 --key-file <("$MS" key machine-area) \
    --keyfile-size 32 --key-slot 1 --disable-external-tokens "$I"; }

p=$("$MS" probe); echo "== probe: $p"
result probe-tpm2 "$(judge [ "$p" = tpm2 ])"
d=$("$MS" describe); rc=$?; echo "== describe (exit $rc):"; echo "$d"
result describe "$(judge [ "$rc" = 0 -a "$(echo "$d" | head -1)" = backend=tpm2 ])"
must old_key_file
echo "== the old key file: $(wc -c < "$OLD/key") bytes, last byte $(tail -c 1 "$OLD/key" | od -An -c | tr -d ' ')"

echo "== a fresh area: slots $(slots), $(area_open)"
result fresh-slot1-only "$(judge [ "$(slots)" = "1:" -a "$(area_open)" = open ])"
MAKER=/var/lib/rouge/machine/machine.area.keeper
echo "== the area's maker: $(cat "$MAKER" 2>&1)"
result maker-recorded "$(judge [ "$(cat "$MAKER" 2>/dev/null)" = tpm2 ])"
# The TEST image lists none after tpm2; with a TPM it is never reached, so
# machine-secret never even made its state folder.
result none-never-reached "$(judge [ ! -e /var/lib/rouge/machine/keeper/none ])"
must sh -c "echo ms1 > $MARK && sync"

# A to B, with a sample of the processes' command lines and environments
# taken from /proc in a loop while the unit migrates the area: a sample (it
# prints how many passes it made), not every process that ran.
must stop_area; must add_old; must kill_new; must is_slots "0:"
echo "== state A: slots $(slots)"
K=$("$MS" key machine-area | od -An -tx1 | tr -d ' \n'); L=$(tr -d '\n' < "$OLD/key")
[ ${#K} = 64 ] && [ ${#L} = 64 ] || { echo "== keys for the sample not read"; result setup no; exit 1; }
rm -f /run/ms1-stop
python3 -I - /run/ms1-stop 3< <(printf '%s,%s' "$K" "$L") > /run/ms1-sampled.txt <<'EOF' &
import os, sys
# The keys to look for come on fd 3, not in this process's arguments.
ks = os.read(3, 256).decode().split(",")
keys = [bytes.fromhex(ks[0]), ks[0].encode(), ks[1].encode(), bytes.fromhex(ks[1])]
seen, hits, n, me = set(), [], 0, str(os.getpid())
while not os.path.exists(sys.argv[1]):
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
J=$(journalctl -b -o cat --no-pager) || { echo "== the journal could not be read"; result setup no; exit 1; }
leaks=0
for k in "$K" "$L" "${K^^}" "${L^^}"; do
    if grep -qF "$k" <<<"$J" || grep -qF "$k" /run/ms1-sampled.txt; then leaks=$((leaks + 1)); fi
done
echo "== after A: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1); keys in the journal or the sample: $leaks"
old_opens; echo "== the previous image's key file still opens slot 0: exit $?"
result previous-image-still-opens "$(judge old_opens)"
result migrated-from-A "$(judge eval '[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ] && new_opens')"
result no-key-seen "$(judge eval 'grep -q "^held a key: 0$" /run/ms1-sampled.txt && grep -q "cryptsetup luksAddKey" /run/ms1-sampled.txt && [ "$leaks" = 0 ]')"

# B, the resting state: opened with the new key, nothing changed.
must stop_area; must is_slots "0:1:"
t=$(date +%s); start_area; journal "$t"
echo "== after B: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1)"
result resting-B "$(judge eval '[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ] && old_opens')"

# Slot 1 taken by a key that is not the keeper's: replaced, authorised by
# the old key; slot 0 kept.
must stop_area; must kill_new; must is_slots "0:"
must cryptsetup luksAddKey --key-file "$OLD/key" --new-key-slot 1 \
    --pbkdf pbkdf2 --pbkdf-force-iterations 1000 "$I" <(head -c 32 /dev/urandom)
must is_slots "0:1:"
new_opens && { echo "== the foreign slot opens with the keeper's key"; result setup no; exit 1; }
echo "== slot 1 foreign: slots $(slots)"
t=$(date +%s); start_area; journal "$t"
echo "== after: slots $(slots), $(area_open), marker $(cat "$MARK" 2>&1)"
result wrong-slot1-replaced "$(judge eval '[ "$(slots)" = "0:1:" ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ] && new_opens && old_opens')"

# A mapping left open by a start that failed after opening it (ExecStop
# does not run then): the next start closes it and goes on. And a second
# start of an open area is no failure.
must stop_area
must cryptsetup open --type luks2 --key-file <("$MS" key machine-area) --keyfile-size 32 --key-slot 1 \
    --disable-external-tokens "$I" rouge-machine-area
t=$(date +%s); start_area; rc=$?; journal "$t"
result stale-mapping-closed "$(judge eval '[ "$rc" = 0 ] && [ "$(area_open)" = open ] && [ "$(cat "$MARK")" = ms1 ]')"
/usr/libexec/rouge/machine-area start; rc=$?
result second-start-ok "$(judge eval '[ "$rc" = 0 ] && [ "$(area_open)" = open ]')"

# The maker's name is for the message only: "none" planted there on a
# machine with a TPM, and tpm2 is still the keeper; the area opens.
must stop_area
must sh -c "printf 'none\n' > $MAKER"
t=$(date +%s); start_area; J3=$(journal "$t"); echo "$J3"
result maker-chooses-nothing "$(judge eval '[ "$(area_open)" = open ] && grep -qx "rouge-machine-area: keeper: tpm2" <<<"$J3" && ! grep -q "keeper: none" <<<"$J3" && [ ! -e /var/lib/rouge/machine/keeper/none ]')"
must sh -c "printf 'tpm2\n' > $MAKER"

# Left in B, with the accounts started.
systemctl start rouge-accounts.service
echo "== end: slots $(slots), $(area_open), accounts $(systemctl is-active rouge-accounts.service)"

#!/bin/bash
# Inside the TEST image, as root (integrity test MS3, task T362): a keeper
# of the machine's secret that crashes while it holds what it would answer
# leaves it nowhere when machine-secret started it: no core file kept, none
# in the journal, nothing in the journal at all. The same keeper started by
# hand, with its core limit raised, is the control: its dump must hold the
# marker, so that the test proves the dispatcher's doing, not an image that
# never keeps dumps.
#
# The keeper is put at run time where a hardware variant's element would
# install it (as in MS2, keeper-hook-guest.sh): both folders copied to /run
# and bind-mounted over /usr's, gone at the next start. What it holds is a
# random marker read from a root-only file in memory, never an argument or
# the environment (which systemd-coredump records). Prints "result NAME
# yes|no" lines and the evidence.
#
#   keeper-dump-guest.sh
set -u
MS=/usr/libexec/rouge/machine-secret
K=/run/keeper-dump
DUMPS=/var/lib/systemd/coredump
KEEPER=/usr/libexec/rouge/variants/dumptest/machine-secret

result() { echo "result $1 $2"; }
judge() { if "$@"; then echo yes; else echo no; fi; }
must() { "$@" || { echo "== set-up step failed: $*"; result setup no; exit 1; }; }
# systemd-coredump works after the crash, in a unit of its own: wait (at most
# 60 s) until the journal has its entry for that process, dump or not.
handled() {
    local pid=$1 i
    for i in $(seq 60); do
        journalctl -o cat --no-pager --since "@$2" COREDUMP_PID="$pid" 2>/dev/null | grep -q . && return 0
        sleep 1
    done
    return 1
}

echo "== kernel.core_pattern: $(cat /proc/sys/kernel/core_pattern)"
echo "== kernel.core_pipe_limit: $(cat /proc/sys/kernel/core_pipe_limit); fs.suid_dumpable: $(cat /proc/sys/fs/suid_dumpable)"
echo "== systemd-coredump.socket: $(systemctl is-enabled systemd-coredump.socket 2>&1) $(systemctl is-active systemd-coredump.socket 2>&1)"
echo "== coredumpctl: $(command -v coredumpctl || echo missing)"
echo "== coredump.conf, as read:"; systemd-analyze cat-config systemd/coredump.conf 2>&1 | grep -v '^#' | grep .
echo "== debug.exception-trace (the kernel logs a crash's registers on arm64 when 1): $(cat /proc/sys/debug/exception-trace 2>&1); kernel.print-fatal-signals: $(cat /proc/sys/kernel/print-fatal-signals 2>&1)"
echo "== python ctypes: $(python3 -I -c 'import ctypes; print("yes")' 2>&1 | tail -1)"
echo "== this shell's core limit: $(ulimit -Sc)/$(ulimit -Hc)"
# The process that reads the key (the machine area's unit: its shell and
# cryptsetup) holds it as surely as the keeper: its limit must be 0 too.
usoft=$(systemctl show -P LimitCORESoft rouge-machine-area.service); uhard=$(systemctl show -P LimitCORE rouge-machine-area.service)
echo "== rouge-machine-area.service's core limit: $usoft/$uhard"
result unit-limit-zero "$(judge [ "$usoft/$uhard" = 0/0 ])"
# What the kernel logs about a crash: registers with print-fatal-signals on
# every architecture, and with exception-trace on aarch64 (on x86_64 it is 1
# by default and logs the fault's addresses and the bytes at the instruction
# pointer, not the registers). Both are the kernels' defaults; this catches
# a change.
pfs=$(cat /proc/sys/kernel/print-fatal-signals); xt=$(cat /proc/sys/debug/exception-trace)
result crash-logging-default "$(judge eval '[ "$pfs" = 0 ] && { [ "$(uname -m)" != aarch64 ] || [ "$xt" = 0 ]; }')"

must mkdir -p -m 0700 "$K" "$K/cwd" "$K/state"
# A marker of 4 + 48 characters, random at each run.
M="T362$(head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n')"
must [ ${#M} = 52 ]
( umask 077; printf '%s' "$M" > "$K/marker" ) || { result setup no; exit 1; }

must cp -a /usr/lib/rouge "$K/lib"
must cp -a /usr/libexec/rouge "$K/libexec"
must mkdir -p "$K/lib/variants/dumptest" "$K/libexec/variants/dumptest"
cat > "$K/libexec/variants/dumptest/machine-secret" <<'EOF'
#!/usr/bin/python3 -I
# A TEST keeper for integrity test MS3 only: not a real keeper. Its derive
# holds the marker in memory (many copies, as a secret's bytes would sit in
# a keeper's buffers) and crashes with SIGSEGV before it answers: a read
# at address 0, or a SIGSEGV sent to itself if ctypes is missing.
import os, resource, signal, sys
a = sys.argv[1:]
if a[:1] == ["probe"]:
    print("dumptest")
elif a[:1] == ["derive"]:
    held = [open("/run/keeper-dump/marker", "rb").read() * 64 for _ in range(16)]
    with open("/run/keeper-dump/seen", "a") as f:
        f.write("%d %d %d\n" % ((os.getpid(),) + resource.getrlimit(resource.RLIMIT_CORE)))
    try:
        import ctypes
        ctypes.string_at(0)          # a real fault: a read at address 0
    except ImportError:
        os.kill(os.getpid(), signal.SIGSEGV)
    print(len(held))
else:
    sys.exit(2)
EOF
must chmod 0755 "$K/libexec/variants/dumptest/machine-secret"
must sh -c "echo $KEEPER > $K/lib/variants/dumptest/machine-secret.conf"

# The control: the same keeper, started by hand with its soft core limit
# raised to its hard one (as any process may), crashes the same way.
must mount --bind "$K/lib" /usr/lib/rouge
must mount --bind "$K/libexec" /usr/libexec/rouge
t0=$(date +%s); sleep 1.1
( cd "$K/cwd" && ulimit -S -c "$(ulimit -H -c)" && ROUGE_KEEPER_STATE="$K/state" exec "$KEEPER" derive x ) >/dev/null 2>&1
read -r cpid csoft chard < <(tail -1 "$K/seen")
echo "== control: keeper $cpid, its core limit $csoft/$chard"
must [ -n "$cpid" ]
handled "$cpid" "$t0" || echo "== control: no entry from systemd-coredump in 60 s"
coredumpctl --no-pager info "$cpid" 2>&1 | grep -E 'PID|Signal|Storage|Size|Message' | head -8
coredumpctl --no-pager -q -o "$K/control.core" dump "$cpid" >/dev/null 2>&1
n=$(grep -a -o "$M" "$K/control.core" 2>/dev/null | wc -l)
echo "== control: its dump $(stat -c %s "$K/control.core" 2>/dev/null || echo 0) bytes, the marker found $n times"
result control-dump-holds-marker "$(judge [ "$n" -gt 0 ])"
rm -f "$K/control.core"

# Through the dispatcher, from a shell whose soft core limit is raised to its
# hard one too: the keeper is asked first (a variant's), crashes in derive,
# and the key is refused.
sleep 1.1; t1=$(date +%s); sleep 1.1
touch "$K/since"
p=$("$MS" probe 2>&1); echo "== probe: $p"
must [ "$p" = dumptest ]
# Its output a pipe, as the machine area gives it (a key is never written
# anywhere else); what came through is counted, never shown.
n=$(cd "$K/cwd" && ulimit -S -c "$(ulimit -H -c)" && "$MS" key machine-area 2>"$K/err" | wc -c)
out="$(cat "$K/err"); $n bytes of key"
echo "== machine-secret key: $out"
read -r kpid ksoft khard < <(tail -1 "$K/seen")
echo "== through machine-secret: keeper $kpid, its core limit $ksoft/$khard"
must [ -n "$kpid" ] && must [ "$kpid" != "$cpid" ]
handled "$kpid" "$t1" || echo "== through machine-secret: no entry from systemd-coredump in 60 s"
echo "== systemd-coredump's entry:"
journalctl -o cat --no-pager --since "@$t1" COREDUMP_PID="$kpid" 2>&1 | head -5
journalctl -o cat --no-pager --since "@$t1" -t systemd-coredump 2>&1 | head -5
echo "== coredumpctl for it:"; coredumpctl --no-pager info "$kpid" 2>&1 | grep -E 'PID|Signal|Storage|Size|Message' | head -8
coredumpctl --no-pager -q -o "$K/kept.core" dump "$kpid" >/dev/null 2>&1
echo "== files under $DUMPS since:"; find "$DUMPS" -newer "$K/since" -type f 2>&1
echo "== the keeper's folder (core_pattern as a file name lands here):"; ls -A "$K/cwd"
nj=$(journalctl -o export --no-pager --since "@$t1" 2>/dev/null | grep -a -c "$M")
echo "== the marker in the journal since: $nj entries"
result refused "$(judge grep -q "dumptest derive: exit -11.* 0 bytes of key" <<<"$out")"
result keeper-limit-zero "$(judge [ "$ksoft/$khard" = 0/0 ])"
result no-dump-kept "$(judge eval '[ ! -s "$K/kept.core" ] && [ -z "$(find "$DUMPS" -newer "$K/since" -type f 2>/dev/null)" ] && [ -z "$(ls -A "$K/cwd")" ]')"
result handler-saw-the-crash "$(judge eval 'journalctl -o cat --no-pager --since "@$t1" COREDUMP_PID="$kpid" | grep -q "without generating a coredump"')"
result marker-not-in-journal "$(judge [ "$nj" = 0 ])"

must umount /usr/libexec/rouge
must umount /usr/lib/rouge
rm -rf "$K"

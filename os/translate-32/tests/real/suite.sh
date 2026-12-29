#!/bin/bash
# suite.sh OUT [CASE...]: real 32-bit programs, each case's output in OUT/CASE and one line
# "CASE exit=N seconds=S sha256=H" on standard output. Runs inside the system that rootfs.sh made.
in=/usr/share/real
out=$1; shift
mkdir -p "$out"
export LC_ALL=C.UTF-8 HOME=$out/home TZ=UTC
mkdir -p "$HOME"
# The interpreter's own tests: those of what goes to the kernel.
tests="test_os test_posix test_subprocess test_threading test_thread test_signal test_mmap test_socket test_select
    test_selectors test_poll test_epoll test_fcntl test_ioctl test_time test_resource test_shutil test_tempfile test_pty
    test_fork1 test_wait3 test_wait4 test_io test_file_eintr test_eintr test_ctypes test_struct test_float test_math
    test_zlib test_sqlite3 test_stat test_glob test_fileio test_largefile test_sysv_ipc test_multiprocessing_fork
    test_asyncio"

c_shell() {
    dash -c 'i=0; while [ $i -lt 1000 ]; do /bin/true; i=$((i+1)); done; echo started $i'
    bash -c 'set -o pipefail; seq 300000 | awk "{print \$1 % 1000}" | sort -n | uniq -c | md5sum; echo ${PIPESTATUS[*]}'
    bash -c 'trap "echo got usr1" USR1; kill -USR1 $$; sleep 0.2 & wait $!; echo $?; diff <(seq 5) <(seq 6); echo $?'
    bash -c 'for i in $(seq 40); do (sleep 0.1; echo $i >>n) & done; wait; sort -n n | md5sum; rm n'
    seq 2000 | xargs -P8 -n10 sh -c 'echo "$@" | wc -w' _ | awk '{s+=$1} END {print s}'
    find /usr/share/common-licenses -type f | sort | tar -cf - -T - | tar -tvf - | awk '{print $3, $6}' | md5sum
}
c_xz() { xz -6 -T4 -c $in/text | tee x.xz | sha256sum; xz -d -T4 -c x.xz | sha256sum; }
c_zstd() { zstd -q -15 -T4 -c $in/text | tee x.zst | sha256sum; zstd -q -d -c x.zst | sha256sum; }
c_pigz() { pigz -9 -p4 -n -c $in/text | tee x.gz | sha256sum; pigz -d -c x.gz | sha256sum; }
c_lame() { lame --quiet -V2 $in/tone.wav x.mp3 && sha256sum x.mp3; }
c_ffmpeg() {
    ffmpeg -v error -f lavfi -i testsrc2=size=640x360:rate=30:duration=6 -i $in/tone.wav -shortest -c:v libx264 -preset medium \
        -threads 4 -c:a aac -flags +bitexact -fflags +bitexact -y x.mp4 && sha256sum x.mp4 &&
        ffmpeg -v error -i x.mp4 -f framemd5 - | sha256sum
}
c_python() { python3 -I $in/scripts.py; }
c_perl() {
    perl -e 'for my $k (1..200) { my $p = open(my $h, "-|") // die; if (!$p) { print $k*$k, "\n"; exit 0 } $s += <$h>; close $h }
             print "$s\n"; my %h; $h{$_ % 5003} .= "x" for 1..2000000; print length($h{7}), "\n"'
}
c_pytests() {
    # One line a test with what became of it; the run's own words and times stay in pytests.log.
    timeout -k 10 900 python3 -m test -j4 --timeout 240 --junit-xml "$PWD/junit.xml" $tests >"$out/pytests.log" 2>&1
    echo "regrtest $?"
    cp junit.xml "$out/junit.xml"
    python3 -I - <<'P'
import xml.etree.ElementTree as E
try:
    suites = E.parse("junit.xml").getroot()
except Exception as e:
    raise SystemExit(f"no report: {e}")
lines = []
for case in suites.iter("testcase"):
    kind = next((c.tag for c in case if c.tag in ("failure", "error", "skipped")), "ok")
    lines.append(f"{case.get('name')} {kind}")
print(*sorted(lines), sep="\n")
P
}

[ $# -gt 0 ] || set -- shell xz zstd pigz lame ffmpeg python perl pytests
for name; do
    work=$out/work-$name
    rm -rf "$work"; mkdir -p "$work"
    start=$EPOCHREALTIME
    (cd "$work" && c_$name) >"$out/$name" 2>"$out/$name.err"
    e=$?
    end=$EPOCHREALTIME
    printf '%s exit=%d seconds=%s sha256=%s\n' "$name" $e "$(awk "BEGIN {printf \"%.2f\", $end - $start}")" \
        "$(sha256sum <"$out/$name" | cut -c1-16)"
    rm -rf "$work"
done

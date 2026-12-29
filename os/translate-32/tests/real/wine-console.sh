#!/bin/sh
# wine-console.sh WORK INSIDE [OPTION...]: the console cases of the Wine trial, run as whoever calls it, on
# the hosted runner (natively) and in the guest (translated) alike. The arguments are those of `flatpak run`
# up to the app, e.g. "--allow=multiarch". WORK holds the programs; it lies in the app's own data, which the app sees as INSIDE.
# One line a case: name, exit status, seconds, what it wrote (the start of it) or its checksum.
work=$1 inside=$2; shift 2
one() {
    name=$1; shift
    start=$(date +%s.%N)
    timeout -k 10 600 flatpak run $flags --env=WINEDEBUG=-all --cwd="$inside" --command=wine org.winehq.Wine//stable-25.08 "$@" >"$work/$name.out" 2>"$work/$name.err"
    e=$?
    end=$(date +%s.%N)
    timeout 300 flatpak run $flags --command=wineserver org.winehq.Wine//stable-25.08 -w >/dev/null 2>&1
    settled=$(date +%s.%N)
    printf '%s exit=%d seconds=%s settled=%s out=%s\n' "$name" $e "$(awk "BEGIN {printf \"%.1f\", $end - $start}")" "$(awk "BEGIN {printf \"%.1f\", $settled - $start}")" \
        "$(tr -d '\r' <"$work/$name.out" | head -c 300 | tr '\n' '|')"
}
flags="$*"
one wineboot wineboot -i
one cmd32 'C:\windows\syswow64\cmd.exe' /c 'ver'
one cmd32-loop 'C:\windows\syswow64\cmd.exe' /c 'for /l %i in (1,1,2000) do @echo %i>>list.txt'
one cmd32-starts 'C:\windows\syswow64\cmd.exe' /c 'for /l %i in (1,1,20) do @C:\windows\syswow64\cmd.exe /c echo %i>>starts.txt'
one 7zr-compress 7zr.exe a -y -mmt4 -mx5 -mtm=off -mtc=off -mta=off -mtr=off x.7z input
one 7zr-test 7zr.exe t x.7z
for f in list.txt starts.txt x.7z; do echo "$f $(sha256sum <"$work/$f" 2>/dev/null | cut -c1-16) $(wc -c <"$work/$f" 2>/dev/null)"; done

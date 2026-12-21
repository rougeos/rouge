#!/bin/bash
# Lab helper: the KVM's virtual media (PiKVM kvmd's /api/msd), used to present
# a disk image to the test machine as a writable USB drive. Reads KVM_HOST and
# KVM_PASS from the repo's gitignored .env; prints neither.
#
#   lab/msd.sh state                 what is stored, what is attached
#   lab/msd.sh upload NAME FILE      store FILE as NAME; FILE.zst is
#                                    decompressed on the fly (raw size from
#                                    FILE minus .zst plus .size, or zstd -l)
#   lab/msd.sh attach NAME           present NAME as a writable USB disk
#                                    (not a CD-ROM) and plug it in
#   lab/msd.sh detach                unplug the virtual drive
#   lab/msd.sh remove NAME           delete NAME from the KVM's storage
#
# On the GL.iNet KVM the drive only reaches the machine when the USB gadget
# has its mass-storage function, which GL.iNet's own setting turns on:
# GET /api/system/otg_functions must show start_cdrom: true (it is the image
# drive, whatever kvmd's cdrom flag says; start_flash is a different thing,
# the KVM's whole storage partition). See lab/README.md.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
set -a; . "$root/.env"; set +a
h="${KVM_HOST#*://}"; h="${h%%/*}"
api() { local m="$1" p="$2"; shift 2; curl -sk -X "$m" -H "X-KVMD-User: admin" -H "X-KVMD-Passwd: $KVM_PASS" "$@" "https://$h$p"; }
ok() { python3 -c 'import json,sys; r=json.load(sys.stdin); print("ok" if r["ok"] else r["result"]); sys.exit(0 if r["ok"] else 1)'; }
case "${1:-}" in
  state)
    api GET /api/msd --max-time 30 | python3 -c '
import json, sys
r = json.load(sys.stdin)["result"]
d = r["drive"]
print("drive: connected=%s cdrom=%s rw=%s image=%s" % (d["connected"], d["cdrom"], d["rw"], (d["image"] or {}).get("name")))
for n, i in r["storage"]["images"].items():
    print("stored: %s %d bytes complete=%s" % (n, i["size"], i["complete"]))
p = r["storage"]["parts"][""]
print("free: %.1f GB of %.1f GB" % (p["free"] / 1e9, p["size"] / 1e9))
up = r["storage"]["uploading"]
if up: print("uploading:", up)' ;;
  upload)
    name="$2"; file="$3"
    if [ "${file%.zst}" != "$file" ]; then
      if [ -f "${file%.zst}.size" ]; then size=$(cat "${file%.zst}.size")
      else size=$(zstd -lv "$file" 2>/dev/null | sed -nE 's/^Decompressed Size:.*\(([0-9]+) B\).*/\1/p'); fi
      [ -n "$size" ] || { echo "raw size unknown: give ${file%.zst}.size"; exit 1; }
      echo "uploading $name: $size bytes, decompressed from $file"
      zstd -dc "$file" | api POST "/api/msd/write?image=$name&remove_incomplete=1" -T - \
        -H 'Content-Type: application/octet-stream' -H "Content-Length: $size" -H 'Transfer-Encoding:' | ok
    else
      # Streamed (-T): --data-binary reads the whole file into memory first,
      # and a 12 GB disk then fails at once with an empty answer (seen
      # 2026-12-21).
      api POST "/api/msd/write?image=$name&remove_incomplete=1" -T "$file" \
        -H 'Content-Type: application/octet-stream' -H 'Transfer-Encoding:' | ok
    fi ;;
  attach)
    api POST /api/msd/set_connected?connected=0 --max-time 30 >/dev/null || true
    api POST "/api/msd/set_params?image=$2&cdrom=0&rw=1" --max-time 30 | ok
    api POST /api/msd/set_connected?connected=1 --max-time 30 | ok ;;
  detach) api POST /api/msd/set_connected?connected=0 --max-time 30 | ok ;;
  remove) api POST "/api/msd/remove?image=$2" --max-time 30 | ok ;;
  *) echo "usage: msd.sh state | upload NAME FILE[.zst] | attach NAME | detach | remove NAME"; exit 2 ;;
esac

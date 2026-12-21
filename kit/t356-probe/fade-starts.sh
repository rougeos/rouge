#!/usr/bin/env bash
# T356 probe (never merged): N fresh starts of the canvas, each switching from Foundations/Type/Text
# to Foundations/Type/Fade truncation, sampled by the first-frame check's own sampler. Prints one
# line a start and, for the first few bad starts, the bad and settled crops of the differing box as
# one base64 PNG (bad above, settled below, 3x).
set -uo pipefail
N=${1:-100}
# CORES (optional, e.g. 0-1): every process of a start is held to those cores, with BUSY loops
# (default 2) spinning on them, as a loaded 4-core runner would leave the background font load.
CORES=${2:-}
BUSY=${3:-2}
cd /src/kit
if [ -n "$CORES" ]; then
  for _ in $(seq 1 "$BUSY"); do taskset -c "$CORES" sh -c 'while :; do :; done' & done
  trap 'kill $(jobs -p) 2>/dev/null' EXIT
  PIN="taskset -c $CORES"
else
  PIN=""
fi
mkdir -p /src/build/ci-logs
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop; kill $(jobs -p) 2>/dev/null' EXIT
bad=0; shown=0
for i in $(seq 1 "$N"); do
  rm -rf /src/build/ci-logs/first-frame-failures
  out=$(timeout 180 $PIN python3 tests/conformance/first_frame.py "Foundations/Type/" 2>&1 | grep -E "^(PASS|FAIL) " | head -1)
  s=$(ls -d /src/build/ci-logs/first-frame-failures/01-* 2>/dev/null | head -1)
  if [ -n "$s" ]; then
    bad=$((bad + 1))
    info=$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d["t_ms"], d["frame"], json.dumps(d["difference_from_settled"]))' "$s/sample.json")
    echo "start $i BAD $info"
    if [ $shown -lt 3 ]; then
      shown=$((shown + 1))
      python3 - "$s" <<'EOF'
import base64, io, json, sys
from PIL import Image
s = sys.argv[1]
box = json.load(open(s + "/sample.json"))["difference_from_settled"]["box"]
x0, y0, x1, y1 = box[0] - 20, box[1] - 8, box[2] + 20, box[3] + 8
crops = [Image.open(f"{s}/{n}.png").convert("RGB").crop((x0, y0, x1, y1)) for n in ("bad", "settled")]
w, h = crops[0].size
out = Image.new("RGB", (w, 2 * h + 4), "red")
out.paste(crops[0], (0, 0)); out.paste(crops[1], (0, h + 4))
out = out.resize((3 * w, 3 * (2 * h + 4)), Image.NEAREST)
b = io.BytesIO(); out.save(b, "PNG")
print("CROP " + base64.b64encode(b.getvalue()).decode())
EOF
    fi
  else
    echo "start $i ${out:-no result}"
  fi
done
echo "DONE bad $bad of $N"

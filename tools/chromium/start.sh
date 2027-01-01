#!/usr/bin/env bash
# The `start` stage, on a free runner of the package's own architecture: starts
# the built browser on a page written here, headless and then on a virtual
# display, and looks at how its own sandbox stands. No page from the network.
#
#     tools/chromium/start.sh FILES OUT     (FILES: the package's files/)
set -uo pipefail
files=$(cd "$1" && pwd)
out=$(mkdir -p "$2" && cd "$2" && pwd)
chrome=$files/chrome
site=$(mktemp -d)
say() { printf '\n== %s\n' "$*"; }

say "what the runner lacks"
uname -m; . /etc/os-release; echo "$PRETTY_NAME"
ldd "$chrome" | grep 'not found' || echo "every library of chrome is here"
sudo apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends ffmpeg xvfb xauth imagemagick >/dev/null
if ldd "$chrome" | grep -q 'not found'; then
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends libnss3 libnspr4 libatk1.0-0t64 \
    libatk-bridge2.0-0t64 libatspi2.0-0t64 libcups2t64 libdrm2 libgbm1 libxkbcommon0 libxcomposite1 libxdamage1 \
    libxfixes3 libxrandr2 libpango-1.0-0 libcairo2 libasound2t64 >/dev/null
  echo "after installing:"; ldd "$chrome" | grep 'not found' || echo "every library of chrome is here"
fi

say "version"
"$chrome" --version

# The page: text, a picture, a script that changes the page, a video.
ffmpeg -loglevel error -f lavfi -i testsrc=size=200x120:rate=1 -frames:v 1 "$site/picture.png"
ffmpeg -loglevel error -f lavfi -i testsrc2=size=320x180:rate=25:duration=3 -c:v libvpx-vp9 "$site/video.webm"
cat > "$site/index.html" <<'HTML'
<!doctype html><meta charset="utf-8"><title>start check</title>
<style>body{font:16px sans-serif;margin:16px}img,video,canvas{border:2px solid #333;margin-right:8px}</style>
<h1 id="head">The script has not run</h1>
<p>Text written by the job: The quick brown fox jumps over the lazy dog. 0123456789</p>
<img src="picture.png" alt="the picture did not load"><video src="video.webm" muted autoplay loop></video>
<pre id="facts"></pre>
<script>
document.getElementById("head").textContent = "The script changed this heading";
const v = document.querySelector("video"), a = document.createElement("video");
const types = {"H.264": 'video/mp4; codecs="avc1.42E01E"', "HEVC": 'video/mp4; codecs="hvc1.1.6.L93.B0"',
  "VP8": 'video/webm; codecs="vp8"', "VP9": 'video/webm; codecs="vp9"', "AV1": 'video/mp4; codecs="av01.0.04M.08"',
  "Theora": 'video/ogg; codecs="theora"', "AAC": 'audio/mp4; codecs="mp4a.40.2"', "MP3": 'audio/mpeg',
  "Opus": 'audio/webm; codecs="opus"', "Vorbis": 'audio/webm; codecs="vorbis"', "FLAC": 'audio/flac', "WAV": 'audio/wav'};
function facts() {
  const img = document.querySelector("img");
  document.getElementById("facts").textContent = [
    "browser: " + navigator.userAgent,
    "picture: " + img.naturalWidth + "x" + img.naturalHeight,
    "video: " + v.videoWidth + "x" + v.videoHeight + ", at " + v.currentTime.toFixed(2) + " s, " +
      v.getVideoPlaybackQuality().totalVideoFrames + " frames, error " + (v.error ? v.error.code : "none"),
    "plays: " + Object.keys(types).filter(k => a.canPlayType(types[k])).join(", "),
    "does not play: " + Object.keys(types).filter(k => !a.canPlayType(types[k])).join(", ")].join("\n");
}
setInterval(facts, 200); facts();
</script>
HTML

# Nothing of the browser's own may reach the network either.
flags=(--no-first-run --no-default-browser-check --disable-background-networking --disable-component-update
       --password-store=basic "--host-resolver-rules=MAP * ~NOTFOUND" --autoplay-policy=no-user-gesture-required)
headless() { timeout 90 "$chrome" "${flags[@]}" --user-data-dir="$(mktemp -d)" --headless --timeout=8000 "$@"; }

say "first start, the runner as it is"
sysctl kernel.apparmor_restrict_unprivileged_userns 2>/dev/null
headless --dump-dom "file://$site/index.html" > "$out/dom.html" 2> "$out/first.log"; code=$?
echo "ended with $code"
if [ $code != 0 ]; then
  grep -m3 -E 'FATAL|ERROR|sandbox' "$out/first.log" | cut -c1-400
  say "the runner's own bar on unprivileged user namespaces lifted; the browser's sandbox stays on"
  sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0
  headless --dump-dom "file://$site/index.html" > "$out/dom.html" 2> "$out/second.log"; code=$?
  echo "ended with $code"
  [ $code != 0 ] && { head -20 "$out/second.log" | cut -c1-400; exit 1; }
fi
sed -n '/<h1/p;/<pre/,/<\/pre>/p' "$out/dom.html"

say "headless picture"
headless --window-size=900,700 --screenshot="$out/headless.png" "file://$site/index.html" 2> "$out/shot.log"
echo "ended with $?"; ls -l "$out/headless.png"

say "the sandbox, looked at in the running processes (no --no-sandbox is given anywhere)"
"$chrome" "${flags[@]}" --user-data-dir="$(mktemp -d)" --headless --remote-debugging-port=0 "file://$site/index.html" > "$out/running.log" 2>&1 &
pid=$!
sleep 10
for p in $pid $(pgrep -f -- "$files/.*--type=(renderer|zygote|gpu-process|utility)"); do
  kind=$(tr '\0' '\n' < /proc/$p/cmdline | grep -m1 -o -- '--type=[a-z-]*' || echo --type=browser)
  # A sandboxed process's namespaces are not readable by its owner: sudo.
  echo "$kind $(grep -E '^(Seccomp|NoNewPrivs):' /proc/$p/status | tr -s '[:space:]' ' ')user=$(sudo readlink /proc/$p/ns/user) pid=$(sudo readlink /proc/$p/ns/pid) net=$(sudo readlink /proc/$p/ns/net)"
done
kill $pid; wait $pid 2>/dev/null
say "what chrome://sandbox says"
headless --dump-dom chrome://sandbox 2>/dev/null | sed -e 's/<[^>]*>/ /g' | grep -vE '^\s*$' | grep -iE 'sandbox|namespace|seccomp|yama|adequately' | head -20

say "on a virtual display, drawing in software"
cat > "$site/display.sh" <<SH
"$chrome" ${flags[*]@Q} --user-data-dir="\$(mktemp -d)" --disable-gpu --window-position=0,0 --window-size=1000,800 "file://$site/index.html" > "$out/display.log" 2>&1 &
p=\$!
sleep 15
import -window root "$out/display.png"
kill -0 \$p && echo "still running after 15 s"
kill \$p; wait \$p 2>/dev/null
SH
timeout 120 xvfb-run -a -s "-screen 0 1000x800x24" bash "$site/display.sh"
ls -l "$out/display.png"

#!/usr/bin/env bash
# The sound family against the real sound server, once, by hand (T570): not a stage of the
# workflow, whose container has no sound server. PipeWire and WirePlumber are fetched from the
# container's distribution into a scratch folder and run from there, with a null output; nothing
# is installed. Run from kit/ in the workflow's container (kit/tests/tools/remote), after
# `cargo build --release --locked` in desktop/system:
#
#   bash ../desktop/system/tests/sound-real.sh SCRATCH
#
# Prints PASS/FAIL lines: the default output read, a change made elsewhere followed, a volume and
# a mute set through the helper and read back, the session manager going and coming back, the
# server going and coming back, the devices listed, one of each chosen and still chosen after a
# restart, and the helper and the server's monitor at rest for 10 s.
set -uo pipefail
kit=$(cd "$(dirname "$0")/../../../kit" && pwd)
W=${1:?usage: sound-real.sh SCRATCH}; R=$W/root; mkdir -p "$W"
pkgs=(pipewire pipewire-libs wireplumber wireplumber-libs pipewire-utils)
if [ ! -x "$R/usr/bin/pw-dump" ]; then
  mkdir -p "$W/rpms" "$R"
  dnf download -q --resolve --setopt=cachedir="$W/cache" --destdir "$W/rpms" "${pkgs[@]}" > "$W/dnf.log" 2>&1 || { echo "FAIL sound-real.fetch: $(tail -1 "$W/dnf.log")"; exit 1; }
  (cd "$R" && for r in "$W"/rpms/*.rpm; do rpm2archive - < "$r" | tar xzf - 2>/dev/null; done)
fi
export PATH=$R/usr/bin:$PATH LD_LIBRARY_PATH=$R/usr/lib64
export XDG_STATE_HOME=$(mktemp -d)
export XDG_RUNTIME_DIR=$(mktemp -d) PIPEWIRE_CONFIG_DIR=$W/pwconf WIREPLUMBER_DATA_DIR=$R/usr/share/wireplumber WIREPLUMBER_CONFIG_DIR=$R/usr/share/wireplumber
export SPA_PLUGIN_DIR=$R/usr/lib64/spa-0.2 PIPEWIRE_MODULE_DIR=$R/usr/lib64/pipewire-0.3
export WIREPLUMBER_MODULE_DIR=$(ls -d "$R"/usr/lib64/wireplumber-0.* | head -1)
export KIT_SYSTEM_TOOLS=$R/usr/bin
rm -rf "$W/pwconf"; cp -r "$R/usr/share/pipewire" "$W/pwconf"; mkdir -p "$W/pwconf/pipewire.conf.d"
# The output the check reads, and enough other outputs and inputs for a server of a desktop's
# size (its memory is measured with them).
{
  echo 'context.objects = ['
  echo '  { factory = adapter args = { factory.name = support.null-audio-sink node.name = "null-speakers" node.description = "Speakers"'
  echo '      media.class = Audio/Sink audio.position = [ FL FR ] monitor.channel-volumes = true priority.session = 3000 } }'
  for i in $(seq 8); do
    echo "  { factory = adapter args = { factory.name = support.null-audio-sink node.name = \"spare-out-$i\" node.description = \"Spare $i\""
    echo "      media.class = Audio/Sink audio.position = [ FL FR ] priority.session = 100 } }"
    echo "  { factory = adapter args = { factory.name = support.null-audio-sink node.name = \"spare-in-$i\" node.description = \"Spare input $i\""
    echo "      media.class = Audio/Source/Virtual audio.position = [ FL FR ] priority.session = 100 } }"
  done
  echo ']'
} > "$W/pwconf/pipewire.conf.d/null.conf"
echo "INFO sound-real: $(pw-dump --version 2>&1 | grep -m1 Linked), $(uname -m)"
python3 "$kit/../desktop/system/tests/sound-real.py" "$kit/../desktop/system/target/release/kit-system"
code=$?
rm -rf "$XDG_RUNTIME_DIR" "$XDG_STATE_HOME" "$W/pwconf"
exit $code

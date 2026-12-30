# Shared by the canvas's host scripts (open, stop, sync-watch). Sourced, not run.
# Builds on the GPU VM's scripts (desktop/dev/gpu-vm/), which own the VM.

CANVAS_DEV=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
KIT=$(cd "$CANVAS_DEV/../../.." && pwd)
source "$KIT/../desktop/dev/gpu-vm/lib.sh"

# Host-side state: pids, logs and the note saying whether `open` started the VM.
CANVAS_STATE=$REPO_ROOT/build/canvas
mkdir -p "$CANVAS_STATE"

# The repository's npm workspace on the guest's own disk (T244): the root's package.json and lock,
# kit/ and the repository's apps/, with node_modules at the root, as in a checkout. Other folders
# go under $GUEST_KIT/.ext/, inside the tree, so their imports of the framework resolve to the
# root's node_modules. Before T244 the guest held kit/ alone, in ~/kit/src (guest_move_old_copy).
ROOT=$(cd "$KIT/.." && pwd)
GUEST_ROOT=rouge
GUEST_KIT=$GUEST_ROOT/kit

clog() { printf '[canvas] %s\n' "$*" >&2; }

ssh_e() { echo "ssh $(ssh_opts | tr '\n' ' ')"; }

# The guest path (relative to the guest home) for a host folder.
guest_path_for() {
  local abs; abs=$(cd "$1" && pwd)
  case $abs/ in
    "$KIT"/*) local rel=${abs#"$KIT"}; echo "$GUEST_KIT${rel}" ;;
    "$ROOT"/apps/*) local rel=${abs#"$ROOT"}; echo "$GUEST_ROOT${rel}" ;;
    *) echo "$GUEST_KIT/.ext/$(basename "$abs")-$(printf '%s' "$abs" | shasum | cut -c1-8)" ;;
  esac
}

# The guest's copy before T244 (kit/ alone in ~/kit/src) becomes the workspace's kit/, so that its
# build (target/) is kept; its node_modules goes, since the packages are now installed at the
# root. Does nothing once moved; refuses, touching nothing, when both folders exist.
guest_move_old_copy() {
  guest_ssh "set -e
    if [ -d kit/src ] && [ -d $GUEST_KIT ]; then
      echo 'both ~/kit/src (the copy from before the workspace moved, T244) and ~/$GUEST_KIT exist in the guest: remove one by hand' >&2; exit 1
    fi
    if [ -d kit/src ]; then
      mkdir -p $GUEST_ROOT
      mv kit/src $GUEST_KIT
      rm -rf $GUEST_KIT/node_modules
      rmdir kit 2>/dev/null || true
      echo '[guest] moved ~/kit/src to ~/$GUEST_KIT' >&2
    fi"
}

# Copy the workspace (sources only) onto the guest's disk: the root's package.json, lock and Yarn, kit/
# and the repository's apps/. Build output, node_modules and the folders of other trees stay as
# they are there.
sync_kit() {
  guest_move_old_copy || die "the guest's copy could not be moved (above)"
  guest_ssh "mkdir -p $GUEST_KIT"
  # Named from the root (-R), so that .yarn/releases and tools/yarn keep their folders.
  (cd "$ROOT" && rsync -aR package.json yarn.lock .yarnrc.yml .yarn/releases tools/yarn -e "$(ssh_e)" "$GUEST_USER@127.0.0.1:$GUEST_ROOT/")
  rsync -a --delete --exclude node_modules --exclude /target/ --exclude dist/ --exclude /tests/results/ \
    --exclude /tests/run/ --exclude '*.db' --exclude '*.db-*' --exclude /.ext/ \
    --exclude __pycache__ --exclude .vite/ \
    -e "$(ssh_e)" "$KIT/" "$GUEST_USER@127.0.0.1:$GUEST_KIT/"
  local d
  for d in apps desktop/apps desktop/system tools/tasks tools/website-shots; do
    [[ -d $ROOT/$d ]] || continue
    guest_ssh "mkdir -p $GUEST_ROOT/$d"
    rsync -a --delete --exclude node_modules --exclude /target/ --exclude dist/ --exclude __pycache__ \
      -e "$(ssh_e)" "$ROOT/$d/" "$GUEST_USER@127.0.0.1:$GUEST_ROOT/$d/"
  done
}

# The UTM window's bounds, "left,top,right,bottom" in Mac points (top-left origin), through UTM's
# scripting interface (no screen access needed). UTM shrinks the window to the guest's first
# mode when the VM boots, so `stop` keeps the bounds and `open` puts them back; the guest then
# follows the window (guest-display.py).
WINDOW_BOUNDS=$CANVAS_STATE/window-bounds
utm_window_bounds() {
  # Not while the window is minimized (open --no-window): its bounds then are not the owner's.
  [[ $(osascript -e "tell application \"UTM\" to get miniaturized of window \"$VM_NAME\"" 2>/dev/null) == false ]] || return 0
  osascript -e "tell application \"UTM\" to get bounds of window \"$VM_NAME\"" 2>/dev/null | tr -d ' '
}
set_utm_window_bounds() {
  osascript -e "tell application \"UTM\" to set bounds of window \"$VM_NAME\" to {$1}" >/dev/null 2>&1
}
# The main display's visible area (below the menu bar, beside the Dock), as window bounds.
main_screen_bounds() {
  osascript -l JavaScript -e 'ObjC.import("AppKit"); var s = $.NSScreen.mainScreen, f = s.frame, v = s.visibleFrame;
    var top = f.size.height - (v.origin.y + v.size.height);
    [v.origin.x, top, v.origin.x + v.size.width, top + v.size.height].join(",")' 2>/dev/null
}

# The build in the guest, through the shared build lock (AGENTS.md: build/locks/heavy). The
# guest's memory and processors are the Mac's, as the OrbStack build machines' are, so a build
# of the renderer in the guest takes one of the three slots and the lock that lets one compile
# of the renderer's main crate run at a time (about 14 GB on the build machines; the guest's
# whole build peaked at 6.9 GB on 2026-12-18). The Mac has no flock: an OrbStack
# machine holds both for as long as a marker file under build/canvas/ exists and is touched, and
# lets go when it is removed, or 2 minutes after this script stopped touching it.
# A build that cannot touch the renderer (the stamp in the guest names this Cargo.lock,
# Cargo.toml and toolchain, and the module exists) runs without the lock: it compiles our own
# crates at most.
build_inputs_hash() {
  cat "$KIT/Cargo.lock" "$KIT/Cargo.toml" "$KIT/rust-toolchain.toml" | shasum -a 256 | cut -c1-64
}
guest_build() {
  local want; want=$(build_inputs_hash)
  local have; have=$(guest_ssh "cat $GUEST_KIT/target/.renderer-inputs 2>/dev/null; test -f $GUEST_KIT/target/addon/kit_node_host.node || echo missing" || true)
  if [[ $have == "$want" ]]; then
    guest_ssh "bash -s -- $GUEST_KIT" < "$CANVAS_DEV/guest-build.sh"
  else
    clog "the renderer is to be built in the guest: taking a shared build slot"
    with_build_lock guest_ssh "bash -s -- $GUEST_KIT $want" < "$CANVAS_DEV/guest-build.sh"
  fi
}
with_build_lock() {
  local locks=$REPO_ROOT/build/locks
  local m=${CANVAS_LOCK_MACHINE:-}
  if [[ -z $m ]] && command -v orb >/dev/null; then
    m=$(orb list -r -q 2>/dev/null | head -1)
  fi
  if [[ ! -x $locks/heavy || -z $m ]]; then
    clog "no shared build lock here (build/locks/heavy and a running OrbStack machine): building without it"
    "$@"; return
  fi
  local mk=$CANVAS_STATE/build-lock.$$ t0; t0=$(date +%s)
  : > "$mk"; rm -f "$mk.held"
  # In the machine: take a slot, then the renderer's lock, say so, and hold both while the
  # marker is there and fresh.
  orb run -m "$m" sh -c '
    "$1" flock "$2" sh -c "
      touch \"\$0.held\"
      while [ -e \"\$0\" ] && [ \$(( \$(date +%s) - \$(stat -c %Y \"\$0\") )) -lt 120 ]; do sleep 2; done
      rm -f \"\$0.held\"" "$3"' sh "$locks/heavy" "$locks/big.lock" "$mk" > "$CANVAS_STATE/build-lock.log" 2>&1 < /dev/null &
  local holder=$!
  local me=$$
  ( while [[ -e $mk ]] && kill -0 "$me" 2>/dev/null; do touch "$mk"; sleep 20; done ) < /dev/null &
  local toucher=$!
  local said=false
  until [[ -e $mk.held ]]; do
    if ! kill -0 "$holder" 2>/dev/null; then
      clog "the build lock could not be taken (build/canvas/build-lock.log): building without it"
      break
    fi
    if ! $said && (( $(date +%s) - t0 > 10 )); then clog "waiting for a build slot (other builds hold them)"; said=true; fi
    sleep 1
  done
  local waited=$(( $(date +%s) - t0 )) rc=0
  [[ -e $mk.held ]] && clog "build slot taken after $waited s"
  t0=$(date +%s)
  "$@" || rc=$?
  rm -f "$mk"
  kill "$toucher" 2>/dev/null || true
  wait "$holder" 2>/dev/null || true
  rm -f "$mk.held"
  clog "the build held the slot for $(( $(date +%s) - t0 )) s (waited $waited s for it)"
  return $rc
}

# UTM keeps the VM's bundle and its shared folder (the main checkout) as paths: after the
# checkout has moved, the VM does not start ("the file couldn't be opened because it doesn't
# exist", or QEMU's "cannot initialize fsdev"). Point the share at the checkout again (as
# desktop/dev/gpu-vm/create does); a bundle UTM still has at the old place needs UTM to be quit
# and opened again, which is left to whoever runs this (UTM may be running other VMs).
check_utm_paths() {
  local file reg
  file=$(osascript -e "tell application \"UTM\" to POSIX path of (file of virtual machine named \"$VM_NAME\" as alias)" 2>/dev/null || true)
  if [[ -n $file && ${file%/} != "$VM_BUNDLE" ]]; then
    die "UTM has the VM at ${file%/}, not $VM_BUNDLE (the checkout moved): quit UTM, then run this again"
  fi
  reg=$(osascript -e "tell application \"UTM\" to set r to registry of virtual machine named \"$VM_NAME\"" \
    -e 'set out to ""' -e 'repeat with f in r' -e 'set out to out & POSIX path of f' -e 'end repeat' -e 'return out' 2>/dev/null || true)
  if [[ ${reg%/} != "$REPO_ROOT" ]]; then
    clog "pointing the VM's shared folder at this checkout (it was ${reg:-none})"
    osascript -e "tell application \"UTM\" to update registry (virtual machine named \"$VM_NAME\") with {POSIX file \"$REPO_ROOT\"}" >/dev/null
  fi
}

# Minimizes UTM's window for the VM as soon as it opens (agents' runs: the window then stays out
# of the way; the guest keeps running, and its display is set from inside the guest). Through
# UTM's scripting interface: no input is sent and nothing is captured.
minimize_utm_window_when_open() {
  # UTM may reuse the window of the stopped VM or open a new one once it starts: keep it
  # minimized for the first 30 s.
  for _ in $(seq 60); do
    osascript -e "tell application \"UTM\" to if (exists window \"$VM_NAME\") then set miniaturized of window \"$VM_NAME\" to true" >/dev/null 2>&1 || true
    sleep 0.5
  done
}

# Copy one folder outside kit/ onto the guest.
sync_ext() {
  local dst; dst=$(guest_path_for "$1")
  guest_ssh "mkdir -p $dst"
  rsync -a --delete --exclude node_modules --exclude dist/ -e "$(ssh_e)" "$1/" "$GUEST_USER@127.0.0.1:$dst/"
}
